//! Per-invocation heap. Stable handles survive compaction and builder growth.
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
    (b"instance", b"(I)I"),
    (b"getField", b"(II)I"),
    (b"putField", b"(III)V"),
    (b"getRef", b"(II)I"),
    (b"putRef", b"(III)V"),
    (b"collect", b"()V"),
    (b"collections", b"()I"),
    (b"objects", b"()I"),
    (b"freeCells", b"()I"),
    (b"check", b"(II)V"),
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
    Instance(u8),
}
#[derive(Clone, Copy, Default)]
struct Object {
    kind: Kind,
    handle: i32,
    refs: u16,
    start: usize,
    len: usize,
}

pub(super) struct Arena {
    objects: [Object; 32],
    count: usize,
    data: [i32; 512],
    used: usize,
    collections: i32,
    occupied: u32,
}

impl Arena {
    pub(super) fn new() -> Self {
        Self {
            objects: [Object::default(); 32],
            count: 0,
            data: [0; 512],
            used: 0,
            collections: 0,
            occupied: 0,
        }
    }
    fn allocate(&mut self, kind: Kind, length: i32) -> Result<i32> {
        let len = usize::try_from(length).map_err(|_| NegativeArraySize)?;
        if self.count == self.objects.len() || len > 512 - self.used {
            return Err(HeapLimit);
        }
        let bit = self.occupied.trailing_ones();
        self.occupied |= 1 << bit;
        let handle = bit as i32 + 1;
        self.data[self.used..self.used + len].fill(0);
        self.objects[self.count] = Object {
            handle,
            refs: 0,
            kind,
            start: self.used,
            len,
        };
        self.used += len;
        self.count += 1;
        Ok(handle)
    }

    fn index(&self, handle: i32) -> Result<usize> {
        if handle == 0 {
            return Err(NullPointer);
        }
        self.objects[..self.count]
            .iter()
            .position(|o| o.handle == handle)
            .ok_or(TypeMismatch)
    }

    pub(super) fn needs_gc(&self, id: usize, args: &[i32]) -> bool {
        let op = id - BASE;
        if op == 21 {
            return true;
        }
        if matches!(op, 0 | 1 | 7 | 16) && self.count == 32 {
            return true;
        }
        let growth = match op {
            0 | 1 => args[0] as usize,
            16 => (args[0] & 31) as usize,
            8 => 1,
            9 => 11,
            10 => 5,
            11 => self.index(args[1]).map_or(0, |i| self.objects[i].len),
            _ => 0,
        };
        growth > 512 - self.used
    }

    // Mark transitively without host recursion, then pack cells in allocation order.
    pub(super) fn collect(&mut self, roots: impl Iterator<Item = i32>) {
        fn bit(handle: i32) -> u32 {
            if (1..=32).contains(&handle) {
                1 << (handle - 1)
            } else {
                0
            }
        }
        let mut live = roots.fold(0, |mask, h| mask | bit(h));
        loop {
            let previous = live;
            for obj in &self.objects[..self.count] {
                if live & bit(obj.handle) == 0 {
                    continue;
                }
                let mut refs = obj.refs;
                while refs != 0 {
                    live |= bit(self.data[obj.start + refs.trailing_zeros() as usize]);
                    refs &= refs - 1;
                }
            }
            if previous == live {
                break;
            }
        }
        self.occupied &= live;
        self.used = 0;
        let mut kept = 0;
        for i in 0..self.count {
            let mut obj = self.objects[i];
            if live & bit(obj.handle) == 0 {
                continue;
            }
            self.data
                .copy_within(obj.start..obj.start + obj.len, self.used);
            obj.start = self.used;
            self.used += obj.len;
            self.objects[kept] = obj;
            kept += 1;
        }
        self.count = kept;
        self.collections += 1;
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
            16 => {
                let layout = args[0];
                if !(32..4096).contains(&layout) || layout & 31 > 16 {
                    return Err(ImageFormat);
                }
                return self.allocate(Kind::Instance((layout >> 5) as u8), layout & 31);
            }
            21 => return Ok(0), // collection runs before the frame pops operands
            22 => return Ok(self.collections),
            23 => return Ok(self.count as i32),
            24 => return Ok(512 - self.used as i32),
            15 if args.contains(&0) => return Ok(i32::from(args[0] == args[1])),
            _ => (),
        }
        let i = self.index(args[0])?;
        let obj = self.objects[i];
        let value = args.get(1).copied().unwrap_or_default();
        match op {
            25 if matches!(obj.kind, Kind::Instance(class) if class as i32 == value) => {
                return Ok(0);
            }
            17..=20 => {
                let field = *args.last().ok_or(ImageFormat)?;
                let slot = (field & 31) as usize;
                if !matches!(obj.kind,Kind::Instance(class) if class as i32 == field>>5)
                    || slot >= obj.len
                {
                    return Err(MissingField);
                }
                let cell = obj.start + slot;
                if op == 18 || op == 20 {
                    if op == 20 && value != 0 {
                        self.index(value)?;
                    }
                    self.objects[i].refs &= !(1 << slot);
                    if op == 20 {
                        self.objects[i].refs |= 1 << slot;
                    }
                    self.data[cell] = value;
                }
                return Ok(self.data[cell]);
            }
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
    fn trace_backwards_through_cycles_and_reuse_holes() {
        let mut a = Arena::new();
        let dead = a.invoke(BASE, &[100]).unwrap();
        let payload = a.invoke(BASE, &[1]).unwrap();
        a.invoke(BASE + 5, &[payload, 0, 123]).unwrap();
        let child = a.invoke(BASE + 16, &[34]).unwrap();
        let root = a.invoke(BASE + 16, &[65]).unwrap();
        a.invoke(BASE + 20, &[root, child, 64]).unwrap();
        a.invoke(BASE + 20, &[child, root, 32]).unwrap();
        a.invoke(BASE + 20, &[child, payload, 33]).unwrap();
        a.collect([root].into_iter());
        assert_eq!((a.count, a.used), (3, 4));
        assert_eq!(a.invoke(BASE + 19, &[root, 64]), Ok(child));
        assert_eq!(a.invoke(BASE + 3, &[payload, 0]), Ok(123));
        assert_eq!(a.invoke(BASE, &[508]), Ok(dead));
        assert!(a.needs_gc(BASE, &[1]));
        a.collect([dead].into_iter());
        assert_eq!((a.count, a.used, a.collections), (1, 508, 2));
        assert_eq!(a.invoke(BASE + 3, &[dead, 0]), Ok(0));
        assert_eq!(a.invoke(BASE, &[5]), Err(HeapLimit));
    }

    #[test]
    fn primitive_field_is_not_a_reference_and_null_breaks_a_link() {
        let mut a = Arena::new();
        let root = a.invoke(BASE + 16, &[34]).unwrap();
        let child = a.invoke(BASE + 16, &[32]).unwrap();
        a.invoke(BASE + 18, &[root, child, 32]).unwrap();
        a.invoke(BASE + 20, &[root, child, 33]).unwrap();
        a.collect([root].into_iter());
        assert_eq!(a.count, 2);
        a.invoke(BASE + 20, &[root, 0, 33]).unwrap();
        a.collect([root].into_iter());
        assert_eq!(a.count, 1);
        assert_eq!(a.invoke(BASE + 17, &[root, 32]), Ok(child));
        assert_eq!(a.invoke(BASE + 19, &[root, 33]), Ok(0));
        assert_eq!(a.invoke(BASE + 25, &[root, 2]), Err(TypeMismatch));
        assert_eq!(a.invoke(BASE + 25, &[0, 1]), Err(NullPointer));
        assert_eq!(a.invoke(BASE + 17, &[root, 34]), Err(MissingField));
        assert_eq!(a.invoke(BASE + 16, &[49]), Err(ImageFormat));
    }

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
        assert_eq!(a.invoke(BASE + 2, &[0]), Err(NullPointer));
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
