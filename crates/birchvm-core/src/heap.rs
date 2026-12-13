use crate::{Error::*, Result};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Empty,
    Int(i32),
    Null,
    Ref(u32),
}

impl Slot {
    pub fn int(self) -> Result<i32> {
        if let Self::Int(v) = self {
            Ok(v)
        } else {
            Err(TypeMismatch)
        }
    }
    pub fn reference(self) -> Result<Self> {
        match self {
            Self::Null | Self::Ref(_) => Ok(self),
            _ => Err(TypeMismatch),
        }
    }
    fn offset(self) -> Result<usize> {
        match self {
            Self::Ref(i) => Ok(i as usize),
            Self::Null => Err(NullPointer),
            _ => Err(TypeMismatch),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Int,
    Array(i32),
    Void,
}

impl Kind {
    pub fn read(input: &mut &[u8]) -> Result<Self> {
        let (kind, rest) = match *input {
            [b'I', rest @ ..] => (Self::Int, rest),
            [b'V', rest @ ..] => (Self::Void, rest),
            [b'[', t, rest @ ..] => {
                let code = match t {
                    b'Z' => 4,
                    b'C' => 5,
                    b'B' => 8,
                    b'S' => 9,
                    b'I' => 10,
                    _ => return Err(Signature),
                };
                (Self::Array(code), rest)
            }
            _ => return Err(Signature),
        };
        *input = rest;
        Ok(kind)
    }
}

/// Handles point to the kind word, followed by length and zero-initialized data.
pub(crate) struct Heap<'a> {
    pub words: &'a mut [i32],
    pub used: usize,
}

impl Heap<'_> {
    pub fn check(&self, value: Slot, kind: Kind) -> Result<()> {
        match (value, kind) {
            (Slot::Int(_), Kind::Int) | (Slot::Null, Kind::Array(_)) => Ok(()),
            (Slot::Ref(i), Kind::Array(k)) if self.words.get(i as usize) == Some(&k) => Ok(()),
            _ => Err(TypeMismatch),
        }
    }

    pub fn allocate(&mut self, kind: usize, n: i32) -> Result<Slot> {
        if !matches!(kind, 4 | 5 | 8..=10) {
            return Err(UnsupportedArray);
        }
        let length = usize::try_from(n).map_err(|_| NegativeArraySize)?;
        let base = self.used;
        let end = base.checked_add(2 + length).ok_or(HeapLimit)?;
        let handle = u32::try_from(base).map_err(|_| HeapLimit)?;
        let block = self.words.get_mut(base..end).ok_or(HeapLimit)?;
        block[0] = kind as i32;
        block[1] = n;
        block[2..].fill(0);
        self.used = end;
        Ok(Slot::Ref(handle))
    }

    pub fn length(&self, reference: Slot) -> Result<i32> {
        Ok(self.words[reference.offset()? + 1])
    }

    pub fn element(&mut self, reference: Slot, index: i32, op: u8) -> Result<(i32, &mut i32)> {
        let base = reference.offset()?;
        let kind = self.words[base];
        if !matches!(
            (kind, op),
            (10, 0x2e | 0x4f) | (4 | 8, 0x33 | 0x54) | (5, 0x34 | 0x55) | (9, 0x35 | 0x56)
        ) {
            return Err(TypeMismatch);
        }
        if index < 0 || index >= self.words[base + 1] {
            return Err(ArrayBounds);
        }
        Ok((kind, &mut self.words[base + 2 + index as usize]))
    }
}
