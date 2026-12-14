//! Per-invocation values. Handles stay stable when a builder grows.
use crate::{Error::*, Result};

pub(super) const BASE: usize = 0x4000;
const OPS: &[(&[u8], &[u8])] = &[
    (b"ints", b"(I)I"),
    (b"bytes", b"(I)I"),
    (b"size", b"(I)I"),
    (b"getInt", b"(II)I"),
    (b"getByte", b"(II)I"),
    (b"putInt", b"(III)V"),
    (b"putByte", b"(III)V"),
    (b"builder", b"()I"),
    (b"appendChar", b"(II)I"),
    (b"appendInt", b"(II)I"),
    (b"appendBool", b"(II)I"),
    (b"appendString", b"(II)I"),
    (b"finish", b"(I)I"),
    (b"length", b"(I)I"),
    (b"charAt", b"(II)I"),
    (b"equal", b"(II)I"),
];
pub(super) fn resolve(name: &[u8], desc: &[u8]) -> Result<usize> {
    OPS.iter()
        .position(|&pair| pair == (name, desc))
        .map(|i| BASE + i)
        .ok_or(ExternalCall)
}

pub(super) fn effect(id: usize) -> Result<(u8, u8)> {
    let (_, desc) = OPS.get(id - BASE).ok_or(ExternalCall)?;
    Ok(((desc.len() - 3) as u8, u8::from(desc.ends_with(b"I"))))
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Kind {
    #[default]
    Int,
    Byte,
    Builder,
    Text,
}
#[derive(Clone, Copy, Default)]
struct Object {
    kind: Kind,
    start: usize,
    len: usize,
}

pub(super) struct Arena {
    objects: [Object; 32],
    count: usize,
    data: [i32; 512],
    used: usize,
}

impl Arena {
    pub(super) fn new() -> Self {
        Self {
            objects: [Object::default(); 32],
            count: 0,
            data: [0; 512],
            used: 0,
        }
    }
    fn allocate(&mut self, kind: Kind, length: i32) -> Result<i32> {
        let len = usize::try_from(length).map_err(|_| NegativeArraySize)?;
        if self.count == self.objects.len() || len > 512 - self.used {
            return Err(HeapLimit);
        }
        self.objects[self.count] = Object {
            kind,
            start: self.used,
            len,
        };
        self.used += len;
        self.count += 1;
        Ok(self.count as i32)
    }

    fn index(&self, handle: i32) -> Result<usize> {
        if handle <= 0 || handle as usize > self.count {
            return Err(TypeMismatch);
        }
        Ok(handle as usize - 1)
    }

    fn push(&mut self, i: usize, ch: i32) -> Result<()> {
        if self.used == 512 {
            return Err(HeapLimit);
        }
        let end = self.objects[i].start + self.objects[i].len;
        let cells = &mut self.data;
        cells.copy_within(end..self.used, end + 1);
        for next in &mut self.objects[i + 1..self.count] {
            next.start += 1;
        }
        self.objects[i].len += 1;
        self.used += 1;
        cells[end] = ch as u16 as i32;
        Ok(())
    }

    pub(super) fn invoke(&mut self, id: usize, args: &[i32]) -> Result<i32> {
        let op = id - BASE;
        match op {
            0 => return self.allocate(Kind::Int, args[0]),
            1 => return self.allocate(Kind::Byte, args[0]),
            7 => return self.allocate(Kind::Builder, 0),
            _ => (),
        }
        let i = self.index(args[0])?;
        let obj = self.objects[i];
        let value = args.get(1).copied().unwrap_or_default();
        match op {
            2 if matches!(obj.kind, Kind::Int | Kind::Byte) => return Ok(obj.len as i32),
            3..=6 | 14 => {
                let kind = match op {
                    3 | 5 => Kind::Int,
                    14 => Kind::Text,
                    _ => Kind::Byte,
                };
                if obj.kind != kind {
                    return Err(TypeMismatch);
                }
                if value as usize >= obj.len {
                    return Err(ArrayBounds);
                }
                let cell = &mut self.data[obj.start + value as usize];
                if op == 5 {
                    *cell = args[2];
                }
                if op == 6 {
                    *cell = args[2] as i8 as i32;
                }
                return Ok(*cell);
            }
            8..=12 if obj.kind == Kind::Builder => match op {
                8 => self.push(i, value)?,
                9 => {
                    let mut n = value.unsigned_abs();
                    if value < 0 {
                        self.push(i, 45)?;
                    }
                    let mut digits = [0; 10];
                    let mut p = 10;
                    loop {
                        p -= 1;
                        digits[p] = 48 + (n % 10) as i32;
                        n /= 10;
                        if n == 0 {
                            break;
                        }
                    }
                    for &c in &digits[p..] {
                        self.push(i, c)?;
                    }
                }
                10 => {
                    let word: &[u8] = if value == 0 { b"false" } else { b"true" };
                    for &c in word {
                        self.push(i, c.into())?;
                    }
                }
                11 => {
                    let src = self.index(value)?;
                    if self.objects[src].kind != Kind::Text {
                        return Err(TypeMismatch);
                    }
                    for j in 0..self.objects[src].len {
                        let c = self.data[self.objects[src].start + j];
                        self.push(i, c)?;
                    }
                }
                _ => self.objects[i].kind = Kind::Text,
            },
            13 if obj.kind == Kind::Text => return Ok(obj.len as i32),
            15 => {
                let other = self.objects[self.index(value)?];
                if obj.kind != Kind::Text || other.kind != Kind::Text {
                    return Ok(i32::from(args[0] == value));
                }
                let cells = &self.data;
                return Ok(i32::from(
                    cells[obj.start..obj.start + obj.len]
                        == cells[other.start..other.start + other.len],
                ));
            }
            _ => return Err(TypeMismatch),
        }
        Ok(args[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_aliases_bounds_and_sign_extension() {
        let mut a = Arena::new();
        let ints = a.invoke(BASE, &[2]).unwrap();
        let bytes = a.invoke(BASE + 1, &[1]).unwrap();
        assert_eq!(a.invoke(BASE + 3, &[ints, 0]), Ok(0));
        a.invoke(BASE + 5, &[ints, 1, i32::MIN]).unwrap();
        a.invoke(BASE + 6, &[bytes, 0, 255]).unwrap();
        assert_eq!(a.invoke(BASE + 3, &[ints, 1]), Ok(i32::MIN));
        assert_eq!(a.invoke(BASE + 4, &[bytes, 0]), Ok(-1));
        assert_eq!(a.invoke(BASE + 3, &[bytes, 0]), Err(TypeMismatch));
        assert_eq!(a.invoke(BASE + 4, &[bytes, -1]), Err(ArrayBounds));
        assert_eq!(a.invoke(BASE + 5, &[ints, 2, 7]), Err(ArrayBounds));
        assert_eq!(a.invoke(BASE + 2, &[0]), Err(TypeMismatch));
        assert_eq!(a.invoke(BASE + 2, &[3]), Err(TypeMismatch));
    }

    #[test]
    fn object_and_storage_budgets_are_independent() {
        let mut a = Arena::new();
        assert_eq!(a.invoke(BASE, &[-1]), Err(NegativeArraySize));
        assert_eq!(a.invoke(BASE, &[513]), Err(HeapLimit));
        let builder = a.invoke(BASE + 7, &[]).unwrap();
        a.invoke(BASE, &[512]).unwrap();
        assert_eq!(a.invoke(BASE + 8, &[builder, 65]), Err(HeapLimit));
        for _ in 2..32 {
            a.invoke(BASE, &[0]).unwrap();
        }
        assert_eq!(a.invoke(BASE, &[0]), Err(HeapLimit));
        assert_eq!(Arena::new().invoke(BASE + 2, &[1]), Err(TypeMismatch));
    }

    #[test]
    fn growing_builders_preserve_other_handles() {
        let mut a = Arena::new();
        let dst = a.invoke(BASE + 7, &[]).unwrap();
        let src = a.invoke(BASE + 7, &[]).unwrap();
        let arr = a.invoke(BASE, &[1]).unwrap();
        a.invoke(BASE + 5, &[arr, 0, 42]).unwrap();
        for ch in "🌲".encode_utf16() {
            a.invoke(BASE + 8, &[src, ch.into()]).unwrap();
        }
        a.invoke(BASE + 12, &[src]).unwrap();
        a.invoke(BASE + 11, &[dst, src]).unwrap();
        a.invoke(BASE + 9, &[dst, i32::MIN]).unwrap();
        a.invoke(BASE + 10, &[dst, 1]).unwrap();
        a.invoke(BASE + 10, &[dst, 0]).unwrap();
        a.invoke(BASE + 12, &[dst]).unwrap();
        let expected = "🌲-2147483648truefalse";
        let n = expected.encode_utf16().count() as i32;
        assert_eq!(a.invoke(BASE + 13, &[dst]), Ok(n));
        for (i, c) in expected.encode_utf16().enumerate() {
            assert_eq!(a.invoke(BASE + 14, &[dst, i as i32]), Ok(c.into()));
        }
        assert_eq!(a.invoke(BASE + 14, &[dst, n]), Err(ArrayBounds));
        assert_eq!(a.invoke(BASE + 8, &[dst, 65]), Err(TypeMismatch));
        assert_eq!(a.invoke(BASE + 15, &[src, dst]), Ok(0));
        assert_eq!(a.invoke(BASE + 3, &[arr, 0]), Ok(42));
    }
}
