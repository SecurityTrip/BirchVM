use crate::heap::{Heap, Kind, Slot};
use crate::{
    Class,
    Error::*,
    Result,
    class::{METHODS, Method, Reader},
    decode,
};

#[derive(Clone, Copy)]
struct Frame<'a> {
    method: Method<'a>,
    base: usize,
    pc: usize,
    sp: usize,
}

impl<'a> Frame<'a> {
    fn enter(
        method: Method<'a>,
        base: usize,
        slots: &mut [Slot],
        checked: &mut [bool; METHODS],
    ) -> Result<Self> {
        let sp = base + method.locals;
        if sp + method.stack > slots.len() {
            return Err(SlotLimit);
        }
        if !checked[method.id] {
            decode::validate(method.code)?;
            checked[method.id] = true;
        }
        slots[base + method.args..sp].fill(Slot::Empty);
        Ok(Self {
            method,
            base,
            pc: 0,
            sp,
        })
    }
    fn local(&self, i: usize) -> Result<usize> {
        if i >= self.method.locals {
            return Err(Local);
        }
        Ok(self.base + i)
    }
    fn pop(&mut self, slots: &[Slot]) -> Result<i32> {
        self.pop_slot(slots)?.int()
    }
    fn pop_slot(&mut self, slots: &[Slot]) -> Result<Slot> {
        if self.sp <= self.base + self.method.locals {
            return Err(OperandStack);
        }
        self.sp -= 1;
        Ok(slots[self.sp])
    }
    fn push(&mut self, slots: &mut [Slot], value: i32) -> Result<()> {
        self.push_slot(slots, Slot::Int(value))
    }
    fn push_slot(&mut self, slots: &mut [Slot], value: Slot) -> Result<()> {
        if self.sp >= self.base + self.method.locals + self.method.stack {
            return Err(OperandStack);
        }
        slots[self.sp] = value;
        self.sp += 1;
        Ok(())
    }
}

/// Fixed slot arena. FRAMES includes the entry method. SLOTS counts tagged cells. HEAP counts 32-bit words.
pub struct Vm<const FRAMES: usize, const SLOTS: usize, const HEAP: usize = 4096> {
    slots: [Slot; SLOTS],
    heap: [i32; HEAP],
}

impl<const FRAMES: usize, const SLOTS: usize, const HEAP: usize> Default
    for Vm<FRAMES, SLOTS, HEAP>
{
    fn default() -> Self {
        Self {
            slots: [Slot::Empty; SLOTS],
            heap: [0; HEAP],
        }
    }
}

impl<const FRAMES: usize, const SLOTS: usize, const HEAP: usize> Vm<FRAMES, SLOTS, HEAP> {
    /// Execute with a shared instruction budget across all calls.
    pub fn run(
        &mut self,
        class: &Class<'_>,
        name: &str,
        descriptor: &str,
        args: &[i32],
        steps: usize,
    ) -> Result<Option<i32>> {
        let method = class.method(name.as_bytes(), descriptor.as_bytes())?;
        if method.args != args.len()
            || method.params.contains(&b'[')
            || matches!(method.returns, Kind::Array(_))
        {
            return Err(Signature);
        }
        if FRAMES == 0 {
            return Err(FrameLimit);
        }
        let s = &mut self.slots;
        let mut checked = [false; METHODS];
        let mut f = Frame::enter(method, 0, s, &mut checked)?;
        for (cell, &arg) in s.iter_mut().zip(args) {
            *cell = Slot::Int(arg);
        }
        let mut heap = Heap {
            words: &mut self.heap,
            used: 0,
        };
        let mut callers = [f; FRAMES];
        let mut depth = 0;
        for _ in 0..steps {
            let mut reader = Reader {
                data: f.method.code,
                pos: f.pc,
            };
            let key = if f.sp > f.base + f.method.locals {
                match s[f.sp - 1] {
                    Slot::Int(v) => v,
                    _ => 0,
                }
            } else {
                0
            };
            let op = decode::decode(&mut reader, key, |_| {})?;
            f.pc = reader.pos;
            let a = op.arg;
            match op.byte {
                0 => {}
                2..=8 => f.push(s, i32::from(op.byte) - 3)?,
                0x10 | 0x11 => f.push(s, a as i32)?,
                0x12 | 0x13 => f.push(s, class.integer(a)?)?,
                0x15 | 0x1a..=0x1d => {
                    let i = if op.byte == 0x15 {
                        a
                    } else {
                        usize::from(op.byte - 0x1a)
                    };
                    let v = s[f.local(i)?].int()?;
                    f.push(s, v)?;
                }
                0x36 | 0x3b..=0x3e => {
                    let i = if op.byte == 0x36 {
                        a
                    } else {
                        usize::from(op.byte - 0x3b)
                    };
                    let index = f.local(i)?;
                    s[index] = Slot::Int(f.pop(s)?);
                }
                1 => f.push_slot(s, Slot::Null)?,
                0x19 | 0x2a..=0x2d => {
                    let index = if op.byte == 0x19 {
                        a
                    } else {
                        usize::from(op.byte - 0x2a)
                    };
                    let value = s[f.local(index)?].reference()?;
                    f.push_slot(s, value)?;
                }
                0x3a | 0x4b..=0x4e => {
                    let index = if op.byte == 0x3a {
                        a
                    } else {
                        usize::from(op.byte - 0x4b)
                    };
                    s[f.local(index)?] = f.pop_slot(s)?.reference()?;
                }
                0xbc => {
                    let n = f.pop(s)?;
                    f.push_slot(s, heap.allocate(a, n)?)?;
                }
                0xbe => {
                    let reference = f.pop_slot(s)?;
                    f.push(s, heap.length(reference)?)?;
                }
                0x2e | 0x33..=0x35 => {
                    let index = f.pop(s)?;
                    let reference = f.pop_slot(s)?;
                    let (_, cell) = heap.element(reference, index, op.byte)?;
                    f.push(s, *cell)?;
                }
                0x4f | 0x54..=0x56 => {
                    let value = f.pop(s)?;
                    let index = f.pop(s)?;
                    let reference = f.pop_slot(s)?;
                    let (kind, cell) = heap.element(reference, index, op.byte)?;
                    *cell = match kind {
                        4 => value & 1,
                        5 => value as u16 as i32,
                        8 => value as i8 as i32,
                        9 => value as i16 as i32,
                        _ => value,
                    };
                }
                0x57 => {
                    f.pop_slot(s)?;
                }
                0x59 => {
                    let value = f.pop_slot(s)?;
                    f.push_slot(s, value)?;
                    f.push_slot(s, value)?;
                }
                0x5c | 0x5f => {
                    let b = f.pop_slot(s)?;
                    let a = f.pop_slot(s)?;
                    if op.byte == 0x5c {
                        for value in [a, b, a, b] {
                            f.push_slot(s, value)?
                        }
                    } else {
                        f.push_slot(s, b)?;
                        f.push_slot(s, a)?;
                    }
                }
                0xa5 | 0xa6 | 0xc6 | 0xc7 => {
                    let rhs = if op.byte >= 0xc6 {
                        Slot::Null
                    } else {
                        f.pop_slot(s)?.reference()?
                    };
                    let lhs = f.pop_slot(s)?.reference()?;
                    if (lhs == rhs) == matches!(op.byte, 0xa5 | 0xc6) {
                        f.pc = a
                    }
                }
                0x74 | 0x91..=0x93 => {
                    let v = f.pop(s)?;
                    f.push(
                        s,
                        match op.byte {
                            0x74 => v.wrapping_neg(),
                            0x91 => v as i8 as i32,
                            0x92 => v as u16 as i32,
                            _ => v as i16 as i32,
                        },
                    )?;
                }
                0x84 => {
                    let i = f.local(a)?;
                    s[i] = Slot::Int(s[i].int()?.wrapping_add(op.delta));
                }
                0x99..=0xa4 => {
                    let rhs = if op.byte >= 0x9f { f.pop(s)? } else { 0 };
                    let lhs = f.pop(s)?;
                    if match (op.byte - 0x99) % 6 {
                        0 => lhs == rhs,
                        1 => lhs != rhs,
                        2 => lhs < rhs,
                        3 => lhs >= rhs,
                        4 => lhs > rhs,
                        _ => lhs <= rhs,
                    } {
                        f.pc = a
                    }
                }
                0xa7 | 0xc8 => f.pc = a,
                0xaa | 0xab => {
                    f.pop(s)?;
                    f.pc = a;
                }
                0xb8 => {
                    if depth + 1 >= FRAMES {
                        return Err(FrameLimit);
                    }
                    let target = class.resolve(a)?;
                    if f.sp - f.base - f.method.locals < target.args {
                        return Err(OperandStack);
                    }
                    // The caller's argument slice becomes the callee's first locals.
                    let mut params = target.params;
                    for &arg in &s[f.sp - target.args..f.sp] {
                        heap.check(arg, Kind::read(&mut params)?)?;
                    }
                    f.sp -= target.args;
                    callers[depth] = f;
                    depth += 1;
                    f = Frame::enter(target, f.sp, s, &mut checked)?;
                }
                0xac | 0xb0 | 0xb1 => {
                    let value = match (op.byte, f.method.returns) {
                        (0xb1, Kind::Void) => None,
                        (0xac, Kind::Int) | (0xb0, Kind::Array(_)) => {
                            let value = f.pop_slot(s)?;
                            heap.check(value, f.method.returns)?;
                            Some(value)
                        }
                        _ => return Err(Return),
                    };
                    if depth == 0 {
                        return value.map(Slot::int).transpose();
                    }
                    depth -= 1;
                    f = callers[depth];
                    if let Some(v) = value {
                        f.push_slot(s, v)?
                    }
                }
                byte => {
                    let rhs = f.pop(s)?;
                    let lhs = f.pop(s)?;
                    f.push(s, binary(byte, lhs, rhs)?)?;
                }
            }
        }
        Err(StepLimit)
    }
}

fn binary(byte: u8, x: i32, y: i32) -> Result<i32> {
    Ok(match byte {
        0x60 => x.wrapping_add(y),
        0x64 => x.wrapping_sub(y),
        0x68 => x.wrapping_mul(y),
        0x6c | 0x70 if y == 0 => return Err(DivisionByZero),
        0x6c => x.wrapping_div(y),
        0x70 => x.wrapping_rem(y),
        0x78 => x.wrapping_shl(y as u32),
        0x7a => x.wrapping_shr(y as u32),
        0x7c => (x as u32).wrapping_shr(y as u32) as i32,
        0x7e => x & y,
        0x80 => x | y,
        0x82 => x ^ y,
        _ => return Err(Format),
    })
}
