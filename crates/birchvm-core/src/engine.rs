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
        slots: &mut [i32],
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
        slots[base + method.args..sp].fill(0);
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
    fn pop(&mut self, slots: &[i32]) -> Result<i32> {
        if self.sp <= self.base + self.method.locals {
            return Err(OperandStack);
        }
        self.sp -= 1;
        Ok(slots[self.sp])
    }
    fn push(&mut self, slots: &mut [i32], value: i32) -> Result<()> {
        if self.sp >= self.base + self.method.locals + self.method.stack {
            return Err(OperandStack);
        }
        slots[self.sp] = value;
        self.sp += 1;
        Ok(())
    }
}

/// Fixed slot arena. FRAMES includes the entry method. SLOTS counts i32 values.
pub struct Vm<const FRAMES: usize, const SLOTS: usize> {
    slots: [i32; SLOTS],
}

impl<const FRAMES: usize, const SLOTS: usize> Default for Vm<FRAMES, SLOTS> {
    fn default() -> Self {
        Self { slots: [0; SLOTS] }
    }
}

impl<const FRAMES: usize, const SLOTS: usize> Vm<FRAMES, SLOTS> {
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
        if method.args != args.len() {
            return Err(Signature);
        }
        if FRAMES == 0 {
            return Err(FrameLimit);
        }
        let s = &mut self.slots;
        let mut checked = [false; METHODS];
        let mut f = Frame::enter(method, 0, s, &mut checked)?;
        s[..args.len()].copy_from_slice(args);
        let mut callers = [f; FRAMES];
        let mut depth = 0;
        for _ in 0..steps {
            let mut reader = Reader {
                data: f.method.code,
                pos: f.pc,
            };
            let key = if f.sp > f.base + f.method.locals {
                s[f.sp - 1]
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
                    let v = s[f.local(i)?];
                    f.push(s, v)?;
                }
                0x36 | 0x3b..=0x3e => {
                    let i = if op.byte == 0x36 {
                        a
                    } else {
                        usize::from(op.byte - 0x3b)
                    };
                    let index = f.local(i)?;
                    s[index] = f.pop(s)?;
                }
                0x57 => {
                    f.pop(s)?;
                }
                0x59 => {
                    let v = f.pop(s)?;
                    f.push(s, v)?;
                    f.push(s, v)?;
                }
                0x5f => {
                    let b = f.pop(s)?;
                    let a = f.pop(s)?;
                    f.push(s, b)?;
                    f.push(s, a)?;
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
                    s[i] = s[i].wrapping_add(op.delta);
                }
                0x99..=0xa6 => {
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
                    f.sp -= target.args;
                    callers[depth] = f;
                    depth += 1;
                    f = Frame::enter(target, f.sp, s, &mut checked)?;
                }
                0xac | 0xb1 => {
                    if (op.byte == 0xac) != f.method.returns {
                        return Err(Return);
                    }
                    let value = if f.method.returns {
                        Some(f.pop(s)?)
                    } else {
                        None
                    };
                    if depth == 0 {
                        return Ok(value);
                    }
                    depth -= 1;
                    f = callers[depth];
                    if let Some(v) = value {
                        f.push(s, v)?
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
