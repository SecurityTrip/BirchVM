use crate::fault::Fault;
use crate::heap::{Heap, Kind, Slot};
use crate::runtime::{CLASSES, Initializers, OBJECT, Runtime};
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
    active_pc: usize,
    pc: usize,
    sp: usize,
    pending: Initializers,
}

impl<'a> Frame<'a> {
    fn enter(
        method: Method<'a>,
        base: usize,
        slots: &mut [Slot],
        checked: &mut [[bool; METHODS]; CLASSES],
    ) -> Result<Self> {
        if method.flags & 0x400 != 0 {
            return Err(MissingMethod);
        }
        let sp = base + method.locals;
        if sp + method.stack > slots.len() {
            return Err(SlotLimit);
        }
        if !checked[method.owner][method.id] {
            decode::validate(method.code, method.handlers)?;
            checked[method.owner][method.id] = true;
        }
        slots[base + method.args..sp].fill(Slot::Empty);
        Ok(Self {
            method,
            base,
            active_pc: 0,
            pc: 0,
            sp,
            pending: Initializers::default(),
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

/// Location of an uncaught guest exception. Indices start at zero.
#[derive(Clone, Copy, Default, Debug)]
pub struct TraceFrame {
    pub class: usize,
    pub method: usize,
    pub pc: usize,
}

/// Fixed slot arena. FRAMES includes the entry method. SLOTS counts tagged cells. HEAP counts 32-bit words.
pub struct Vm<const FRAMES: usize, const SLOTS: usize, const HEAP: usize = 4096> {
    trace: [TraceFrame; FRAMES],
    trace_len: usize,
    slots: [Slot; SLOTS],
    heap: [i32; HEAP],
    marks: [u8; HEAP],
    /// Latest execution statistics, including failed allocations.
    pub statistics: crate::HeapStatistics,
    /// Disable for a monotonic heap without collection pauses.
    pub gc_enabled: bool,
    /// Sink for System.out.println. One callback per line, without a newline.
    pub output: Option<fn(core::fmt::Arguments<'_>)>,
    /// Optional monotonic nanosecond clock for collection diagnostics.
    pub clock: Option<fn() -> u64>,
}

impl<const FRAMES: usize, const SLOTS: usize, const HEAP: usize> Default
    for Vm<FRAMES, SLOTS, HEAP>
{
    fn default() -> Self {
        Self {
            trace: [TraceFrame::default(); FRAMES],
            trace_len: 0,
            slots: [Slot::Empty; SLOTS],
            heap: [0; HEAP],
            marks: [0; HEAP],
            statistics: crate::HeapStatistics {
                capacity: HEAP,
                ..Default::default()
            },
            gc_enabled: true,
            output: None,
            clock: None,
        }
    }
}

impl<const FRAMES: usize, const SLOTS: usize, const HEAP: usize> Vm<FRAMES, SLOTS, HEAP> {
    /// Most recent uncaught guest exception, innermost frame first.
    pub fn trace(&self) -> &[TraceFrame] {
        &self.trace[..self.trace_len]
    }
    /// Execute with a shared instruction budget across all calls.
    pub fn run(
        &mut self,
        class: &Class<'_>,
        name: &str,
        descriptor: &str,
        args: &[i32],
        steps: usize,
    ) -> Result<Option<i32>> {
        self.run_classes(core::slice::from_ref(class), name, descriptor, args, steps)
    }

    /// Link a closed class set. The first class supplies the static entry point.
    /// Each run owns fresh static state and heap storage.
    pub fn run_classes(
        &mut self,
        classes: &[Class<'_>],
        name: &str,
        descriptor: &str,
        args: &[i32],
        steps: usize,
    ) -> Result<Option<i32>> {
        self.trace_len = 0;
        self.statistics = crate::HeapStatistics {
            capacity: HEAP,
            ..Default::default()
        };
        self.heap.fill(0);
        let mut rt = Runtime::link(classes)?;
        let method = rt.lookup(0, name.as_bytes(), descriptor.as_bytes())?;
        if method.flags & 8 == 0 || name.starts_with('<') {
            return Err(Signature);
        }
        if method.args != args.len()
            || method.params.iter().any(|&v| v != b'I')
            || !matches!(method.returns, Kind::Int | Kind::Void)
        {
            return Err(Signature);
        }
        if FRAMES == 0 {
            return Err(FrameLimit);
        }
        let s = &mut self.slots;
        let mut checked = [[false; METHODS]; CLASSES];
        let mut f = Frame::enter(method, 0, s, &mut checked)?;
        for (cell, &arg) in s.iter_mut().zip(args) {
            *cell = Slot::Int(arg);
        }
        let mut heap = Heap {
            words: &mut self.heap,
            cursor: 0,
            marks: &mut self.marks,
            stats: &mut self.statistics,
            enabled: self.gc_enabled,
            clock: self.clock,
        };
        let mut callers = [f; FRAMES];
        let mut depth = 0;
        f.pending = rt.plan(method.owner);
        let mut serial = 0u32;
        for _ in 0..steps {
            if let Some(init) = rt.next_initializer(&mut f.pending)? {
                if depth + 1 >= FRAMES {
                    return Err(FrameLimit);
                }
                callers[depth] = f;
                depth += 1;
                f = Frame::enter(init, f.sp, s, &mut checked)?;
            }
            let class = &classes[f.method.owner];
            let pc = f.pc;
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
            f.active_pc = pc;
            let mut thrown = None;
            let result = (|| -> Result<Option<Option<i32>>> {
                match op.byte {
                    0 => {}
                    2..=8 => f.push(s, i32::from(op.byte) - 3)?,
                    0x10 | 0x11 => f.push(s, a as i32)?,
                    0x12 | 0x13 => {
                        if let Ok(n) = class.integer(a) {
                            f.push(s, n)?
                        } else {
                            class.literal(a)?;
                            f.push_slot(s, Slot::Text(f.method.owner as u8, a as u16))?;
                        }
                    }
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
                        let handle = heap.allocate(a, n, &rt, &s[..f.sp])?;
                        f.push_slot(s, handle)?;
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
                    0x5a => {
                        let b = f.pop_slot(s)?;
                        let a = f.pop_slot(s)?;
                        for v in [b, a, b] {
                            f.push_slot(s, v)?
                        }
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
                        let equal = match (lhs, rhs) {
                            (Slot::Text(c, i), Slot::Text(d, j)) => {
                                classes[c as usize].literal(i as usize)?
                                    == classes[d as usize].literal(j as usize)?
                            }
                            _ => lhs == rhs,
                        };
                        if equal == matches!(op.byte, 0xa5 | 0xc6) {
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
                    0xbb => {
                        let name = class.class_name(a)?;
                        if let Some(kind) = Fault::named(name) {
                            serial = serial.checked_add(1).ok_or(StepLimit)?;
                            f.push_slot(s, Slot::Fault(kind, serial))?;
                            return Ok(None);
                        }
                        let id = rt.id(name)?;
                        let size = rt.size(id)?;
                        if rt.needs_init(id) {
                            f.pc = pc;
                            f.pending = rt.plan(id);
                            return Ok(None);
                        }
                        let handle = heap.instance(id, size, &rt, &s[..f.sp])?;
                        f.push_slot(s, handle)?;
                    }
                    0xbf => match f.pop_slot(s)? {
                        Slot::Fault(kind, id) => {
                            thrown = Some(id);
                            return Err(kind.error());
                        }
                        Slot::Null => return Err(NullPointer),
                        _ => return Err(TypeMismatch),
                    },
                    0xc0 | 0xc1 => {
                        let value = f.pop_slot(s)?;
                        let yes = rt.matches(&heap, value, class.class_name(a)?)?;
                        if op.byte == 0xc1 {
                            f.push(s, i32::from(yes))?
                        } else if yes || value == Slot::Null {
                            f.push_slot(s, value)?
                        } else {
                            return Err(ClassCast);
                        }
                    }
                    0xb2..=0xb5 => {
                        let member = class.member(a, op.byte)?;
                        if op.byte == 0xb2
                            && member.owner == b"java/lang/System"
                            && member.name == b"out"
                            && member.desc == b"Ljava/io/PrintStream;"
                        {
                            f.push_slot(s, Slot::Output)?;
                            return Ok(None);
                        }
                        let is_static = op.byte <= 0xb3;
                        let field = rt.field(&member, is_static)?;
                        if is_static && rt.needs_init(field.owner) {
                            f.pc = pc;
                            f.pending = rt.plan(field.owner);
                            return Ok(None);
                        }
                        let value = if matches!(op.byte, 0xb3 | 0xb5) {
                            let v = f.pop_slot(s)?;
                            rt.check(&heap, v, field.kind)?;
                            Some(v)
                        } else {
                            None
                        };
                        if is_static {
                            if let Some(v) = value {
                                rt.statics[field.index] = v
                            } else {
                                f.push_slot(s, rt.statics[field.index])?
                            }
                        } else {
                            let receiver = f.pop_slot(s)?;
                            rt.receiver(&heap, receiver, field.owner)?;
                            let cell = heap.field(receiver, field.index)?;
                            if let Some(v) = value {
                                *cell = match v {
                                    Slot::Int(i) => i,
                                    Slot::Null => 0,
                                    Slot::Ref(offset) => i32::try_from(offset)
                                        .ok()
                                        .and_then(|i| i.checked_add(1))
                                        .ok_or(HeapLimit)?,
                                    Slot::Empty
                                    | Slot::Output
                                    | Slot::Text(..)
                                    | Slot::Fault(..) => return Err(TypeMismatch),
                                };
                            } else {
                                let v = if field.kind == Kind::Int {
                                    Slot::Int(*cell)
                                } else if *cell == 0 {
                                    Slot::Null
                                } else {
                                    Slot::Ref((*cell - 1) as u32)
                                };
                                f.push_slot(s, v)?;
                            }
                        }
                    }
                    0xb6..=0xb9 => {
                        let member = class.member(a, op.byte)?;
                        if op.byte == 0xb6
                            && member.owner == b"java/lang/String"
                            && member.name == b"length"
                            && member.desc == b"()I"
                        {
                            match f.pop_slot(s)? {
                                Slot::Null => return Err(NullPointer),
                                Slot::Text(c, i) => f.push(
                                    s,
                                    classes[c as usize].literal(i as usize)?.chars().count() as i32,
                                )?,
                                _ => return Err(TypeMismatch),
                            }
                            return Ok(None);
                        }
                        if op.byte == 0xb6
                            && member.owner == b"java/io/PrintStream"
                            && member.name == b"println"
                        {
                            let arg = match member.desc {
                                b"()V" => Slot::Empty,
                                b"(I)V" => Slot::Int(f.pop(s)?),
                                b"(Ljava/lang/String;)V" => f.pop_slot(s)?.reference()?,
                                _ => return Err(Signature),
                            };
                            match f.pop_slot(s)? {
                                Slot::Null => return Err(NullPointer),
                                Slot::Output => {}
                                _ => return Err(TypeMismatch),
                            }
                            let output = self.output.ok_or(Platform)?;
                            match arg {
                                Slot::Text(c, i) => output(format_args!(
                                    "{}",
                                    classes[c as usize].literal(i as usize)?
                                )),
                                Slot::Int(n) => output(format_args!("{n}")),
                                Slot::Null => output(format_args!("null")),
                                Slot::Empty => output(format_args!("")),
                                _ => return Err(TypeMismatch),
                            }
                            return Ok(None);
                        }
                        if op.byte == 0xb7
                            && member.name == b"<init>"
                            && member.desc == b"()V"
                            && let Some(kind) = Fault::named(member.owner)
                        {
                            if !matches!(f.pop_slot(s)?,Slot::Fault(actual,_) if actual==kind) {
                                return Err(TypeMismatch);
                            }
                            return Ok(None);
                        }
                        if op.byte == 0xb8
                            && member.owner == b"java/lang/System"
                            && member.name == b"gc"
                            && member.desc == b"()V"
                        {
                            heap.collect(&rt, &s[..f.sp]);
                            return Ok(None);
                        }
                        if op.byte == 0xb7
                            && member.owner == OBJECT
                            && member.name == b"<init>"
                            && member.desc == b"()V"
                        {
                            heap.actual(f.pop_slot(s)?)?;
                            return Ok(None);
                        }
                        let mut target = rt.declared(&member, op.byte)?;
                        let instance = op.byte != 0xb8;
                        if f.sp - f.base - f.method.locals < target.args {
                            return Err(OperandStack);
                        }
                        let base = f.sp - target.args;
                        if instance {
                            if op.byte == 0xb9 && op.count != target.args {
                                return Err(Signature);
                            }
                            let actual = rt.receiver(&heap, s[base], rt.id(member.owner)?)?;
                            if op.byte != 0xb7 {
                                target = rt.lookup(actual, member.name, member.desc)?;
                                if target.flags & 8 != 0 {
                                    return Err(Signature);
                                }
                            }
                        } else if rt.needs_init(target.owner) {
                            f.pc = pc;
                            f.pending = rt.plan(target.owner);
                            return Ok(None);
                        }
                        if depth + 1 >= FRAMES {
                            return Err(FrameLimit);
                        }
                        let mut params = target.params;
                        for &arg in &s[base + usize::from(instance)..f.sp] {
                            rt.check(&heap, arg, Kind::read(&mut params)?)?;
                        }
                        f.sp = base;
                        callers[depth] = f;
                        depth += 1;
                        f = Frame::enter(target, base, s, &mut checked)?;
                    }
                    0xac | 0xb0 | 0xb1 => {
                        let value = match (op.byte, f.method.returns) {
                            (0xb1, Kind::Void) => None,
                            (0xac, Kind::Int) | (0xb0, Kind::Array(_) | Kind::Object(_)) => {
                                let value = f.pop_slot(s)?;
                                rt.check(&heap, value, f.method.returns)?;
                                Some(value)
                            }
                            _ => return Err(Return),
                        };
                        if depth == 0 {
                            return value.map(Slot::int).transpose().map(Some);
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
                Ok(None)
            })();
            match result {
                Ok(Some(value)) => return Ok(value),
                Ok(None) => {}
                Err(error) => {
                    let Some(kind) = Fault::from_error(error) else {
                        return Err(error);
                    };
                    loop {
                        if let Some(pc) =
                            kind.handler(&classes[f.method.owner], f.method, f.active_pc)?
                        {
                            let id = if let Some(id) = thrown {
                                id
                            } else {
                                serial = serial.checked_add(1).ok_or(StepLimit)?;
                                serial
                            };
                            f.sp = f.base + f.method.locals;
                            f.pc = pc;
                            f.push_slot(s, Slot::Fault(kind, id))?;
                            self.trace_len = 0;
                            break;
                        }
                        self.trace[self.trace_len] = TraceFrame {
                            class: f.method.owner,
                            method: f.method.id,
                            pc: f.active_pc,
                        };
                        self.trace_len += 1;
                        if depth == 0 || f.method.initializer {
                            return Err(error);
                        }
                        depth -= 1;
                        f = callers[depth];
                    }
                }
            }
        }
        Err(StepLimit)
    }
}

pub(crate) fn binary(byte: u8, x: i32, y: i32) -> Result<i32> {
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
