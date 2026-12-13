use crate::{Error::*, Result, runtime::Runtime};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Empty,
    Int(i32),
    Null,
    Ref(u32),
    Output,
    Text(u8, u16),
    Fault(crate::fault::Fault, u32),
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
            Self::Null | Self::Ref(_) | Self::Output | Self::Text(..) | Self::Fault(..) => Ok(self),
            _ => Err(TypeMismatch),
        }
    }
    pub fn offset(self) -> Result<usize> {
        match self {
            Self::Ref(i) => Ok(i as usize),
            Self::Null => Err(NullPointer),
            _ => Err(TypeMismatch),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind<'a> {
    Object(&'a [u8]),
    Int,
    Array(i32),
    Void,
}

impl<'a> Kind<'a> {
    pub fn read(input: &mut &'a [u8]) -> Result<Self> {
        let (kind, rest) = match *input {
            [b'L', tail @ ..] => {
                let end = tail.iter().position(|&b| b == b';').ok_or(Signature)?;
                if end == 0 || tail[..end].iter().any(|b| matches!(*b, b'.' | b'[')) {
                    return Err(Signature);
                }
                (Self::Object(&tail[..end]), &tail[end + 1..])
            }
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

/// Per-invocation counters. Capacity, used and free space are in 32-bit words.
#[derive(Default, Debug, Clone, Copy)]
pub struct HeapStatistics {
    pub capacity: usize,
    pub used: usize,
    pub allocations: u64,
    pub collected: u64,
    pub reachable: usize,
    pub cycles: u64,
    pub last_pause_ns: Option<u64>,
    pub max_pause_ns: Option<u64>,
}

impl HeapStatistics {
    /// Aggregate free space, which can be fragmented.
    pub fn free(&self) -> usize {
        self.capacity - self.used
    }
}

/// Handles point to the kind word, followed by length and zero-initialized data.
pub(crate) struct Heap<'a> {
    pub words: &'a mut [i32],
    pub cursor: usize,
    pub marks: &'a mut [u8],
    pub stats: &'a mut HeapStatistics,
    pub enabled: bool,
    pub clock: Option<fn() -> u64>,
}

impl Heap<'_> {
    pub fn tag(&self, reference: Slot) -> Result<i32> {
        self.words
            .get(reference.offset()?)
            .copied()
            .ok_or(TypeMismatch)
    }
    pub fn actual(&self, reference: Slot) -> Result<usize> {
        let tag = self.tag(reference)?;
        if tag >= 0 {
            return Err(TypeMismatch);
        }
        Ok((!tag) as usize)
    }
    pub fn instance(
        &mut self,
        id: usize,
        count: usize,
        rt: &Runtime,
        roots: &[Slot],
    ) -> Result<Slot> {
        self.block(!(id as i32), count as i32, rt, roots)
    }
    pub fn field(&mut self, reference: Slot, index: usize) -> Result<&mut i32> {
        let base = reference.offset()?;
        if self.tag(reference)? >= 0 || index >= self.words[base + 1] as usize {
            return Err(TypeMismatch);
        }
        self.words.get_mut(base + 2 + index).ok_or(TypeMismatch)
    }

    pub fn allocate(&mut self, kind: usize, n: i32, rt: &Runtime, roots: &[Slot]) -> Result<Slot> {
        if !matches!(kind, 4 | 5 | 8..=10) {
            return Err(UnsupportedArray);
        }
        self.block(kind as i32, n, rt, roots)
    }
    fn reserve(&mut self, count: usize) -> Option<usize> {
        let mut i = self.cursor;
        while i <= self.words.len().checked_sub(count)? {
            let start = i;
            while i - start < count && self.words[i] == 0 {
                i += 1
            }
            if i - start == count {
                self.cursor = i;
                self.stats.used += count;
                self.stats.allocations += 1;
                return Some(start);
            }
            i += 2 + self.words[i + 1] as usize;
        }
        None
    }
    fn block(&mut self, kind: i32, n: i32, rt: &Runtime, roots: &[Slot]) -> Result<Slot> {
        let count = usize::try_from(n)
            .map_err(|_| NegativeArraySize)?
            .checked_add(2)
            .ok_or(HeapLimit)?;
        if count > self.words.len() {
            return Err(HeapLimit);
        }
        let base = if let Some(at) = self.reserve(count) {
            at
        } else {
            self.collect(rt, roots);
            self.reserve(count).ok_or(HeapLimit)?
        };
        let handle = u32::try_from(base).map_err(|_| HeapLimit)?;
        self.words[base] = kind;
        self.words[base + 1] = n;
        Ok(Slot::Ref(handle))
    }

    /// The caller stack occupies one contiguous prefix including every live
    /// local and operand. Suspended frame metadata contains no guest handles.
    pub fn collect(&mut self, rt: &Runtime, roots: &[Slot]) {
        if !self.enabled {
            return;
        }
        let start = self.clock.map(|now| now());
        for slot in roots.iter().chain(&rt.statics) {
            if let Slot::Ref(offset) = slot {
                self.marks[*offset as usize] = 1
            }
        }
        let mut live = 0;
        // White, gray and black are 0, 1 and 2. Repeat scans avoid a
        // variable-size traversal stack on long lists and cyclic graphs.
        loop {
            let mut changed = false;
            for base in 0..self.marks.len() {
                if self.marks[base] != 1 {
                    continue;
                }
                self.marks[base] = 2;
                live += 1;
                let tag = self.words[base];
                if tag < 0 {
                    for i in 0..self.words[base + 1] as usize {
                        if rt.reference_field((!tag) as usize, i) {
                            let word = self.words[base + 2 + i];
                            if word != 0 && self.marks[(word - 1) as usize] == 0 {
                                self.marks[(word - 1) as usize] = 1;
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut base = 0;
        while base < self.words.len() {
            if self.words[base] == 0 {
                base += 1;
                continue;
            }
            let count = self.words[base + 1] as usize + 2;
            if self.marks[base] == 0 {
                self.words[base..base + count].fill(0);
                self.stats.used -= count;
                self.stats.collected += 1;
            }
            self.marks[base] = 0;
            base += count;
        }
        self.cursor = 0;
        self.stats.cycles += 1;
        self.stats.reachable = live;
        if let (Some(start), Some(now)) = (start, self.clock) {
            let elapsed = now().saturating_sub(start);
            self.stats.last_pause_ns = Some(elapsed);
            self.stats.max_pause_ns = self.stats.max_pause_ns.max(Some(elapsed));
        }
    }

    pub fn length(&self, reference: Slot) -> Result<i32> {
        if self.tag(reference)? < 0 {
            return Err(TypeMismatch);
        }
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
