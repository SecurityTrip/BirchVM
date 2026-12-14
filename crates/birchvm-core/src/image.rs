//! BVM1 embedded integer profiles with bounded static calls.
mod board;
mod values;
use crate::{Class, Error::*, Result, class::Reader, decode, heap::Kind};
pub use board::DeviceOp;

/// Includes the 12-byte header and CRC trailer.
pub const MAX_IMAGE: usize = MAX_CODE + HEADER + 4;
const METHODS: usize = 32;
const FRAMES: usize = 16;
const CALL: usize = 0x8000;
const LCD_FIELDS: [&[u8]; 5] = [b"address", b"light", b"control", b"width", b"height"];
const ENTRY: usize = 6;
const HEADER: usize = 12;
const MAX_CODE: usize = 4096;
const GPIO: usize = 1;
const SLEEP: usize = 2;
const UART: usize = 3;
const PWM: usize = 4;
const I2C: usize = 5;
const WIFI: usize = 6;
const UDP: usize = 7;
const SCAN: usize = 8;
const JOIN: usize = 9;
const IP: usize = 10;
const PANEL: usize = 11;
const BOARD: usize = 12;

/// Native calls available to the bounded integer profile.
pub trait Platform {
    /// Scalar hardware calls. The linker checks the argument count.
    fn device(&mut self, _op: DeviceOp, _args: &[i32]) -> Result<i32> {
        Err(Platform)
    }
    fn write(&mut self, pin: i32, level: i32) -> Result<()>;
    fn sleep(&mut self, ms: i32) -> Result<()>;
    fn uart(&mut self, value: i32) -> Result<()>;
    fn pwm(&mut self, _pin: i32, _duty: i32) -> Result<()> {
        Err(Platform)
    }
    fn i2c(&mut self, _address: i32, _byte: i32) -> Result<()> {
        Err(Platform)
    }
    fn scan(&mut self) -> Result<()> {
        Err(Platform)
    }
    fn wifi(&mut self) -> Result<()> {
        Err(Platform)
    }
    fn join(&mut self) -> Result<bool> {
        Err(Platform)
    }
    fn ip_octet(&mut self, _index: i32) -> Result<u8> {
        Err(Platform)
    }
    fn panel(&mut self, _index: i32) -> Result<u8> {
        Err(Platform)
    }
    fn udp(&mut self, _byte: i32) -> Result<()> {
        Err(Platform)
    }
}

fn crc(data: &[u8]) -> u32 {
    let mut value = !0u32;
    for &byte in data {
        value ^= u32::from(byte);
        for _ in 0..8 {
            value = (value >> 1) ^ if value & 1 != 0 { 0xedb88320 } else { 0 };
        }
    }
    !value
}

/// Link an argument-free static void method into a caller-owned buffer.
pub fn link<'a>(class: &Class<'_>, name: &str, out: &'a mut [u8]) -> Result<&'a [u8]> {
    if class.parent != b"java/lang/Object"
        || name.starts_with('<')
        || !matches!(class.method(0, b"<clinit>", b"()V"), Err(MissingMethod))
    {
        return Err(UnsupportedClass);
    }
    let main = class.method(0, name.as_bytes(), b"()V")?;
    let mut methods = [main; METHODS];
    let mut count = 1;
    let mut index = 0;
    let mut calls = false;
    let mut profile = 2;
    let mut n = HEADER;
    let buf = out.get_mut(..HEADER).ok_or(ImageFormat)?;
    buf.copy_from_slice(b"BVM1\x01\x01\0\0\0\0\0\0");
    while index < count {
        let m = methods[index];
        if m.flags & 8 == 0
            || !m.handlers.is_empty()
            || m.code.is_empty()
            || !matches!(m.returns, Kind::Int | Kind::Void)
            || m.params.iter().any(|&b| b != b'I')
            || m.stack > 16
            || m.locals > 16
        {
            return Err(Signature);
        }
        let start = n;
        n += m.code.len();
        if n > HEADER + MAX_CODE {
            return Err(ImageFormat);
        }
        out.get_mut(start..n)
            .ok_or(ImageFormat)?
            .copy_from_slice(m.code);
        let mut r = Reader::new(m.code);
        while r.pos < m.code.len() {
            let op = decode::decode(&mut r, 0, |_| {})?;
            if matches!(op.byte, 0x59 | 0x5c | 0x5f | 0x91 | 0x92) {
                profile = profile.max(3);
                calls = true;
            }
            if matches!(op.byte, 0xb2 | 0xb3) {
                let field = class.member(op.arg, op.byte)?;
                if field.owner != b"dev/birchvm/hardware/Lcd" || field.desc != b"I" {
                    return Err(MissingField);
                }
                let id = LCD_FIELDS
                    .iter()
                    .position(|&name| name == field.name)
                    .ok_or(MissingField)?;
                out[start + r.pos - 2..start + r.pos].copy_from_slice(&(id as u16).to_be_bytes());
                calls = true;
                continue;
            }
            if op.byte != 0xb8 {
                continue;
            }
            let member = class.member(op.arg, op.byte)?;
            let target = &mut out[start + r.pos - 2..start + r.pos];
            if member.owner == b"dev/birchvm/hardware/Board" {
                let id = board::resolve(member.name, member.desc)?;
                target.copy_from_slice(&(id as u16).to_be_bytes());
                out[11] |= 1 << (BOARD - 9);
                continue;
            }
            if member.owner == b"dev/birchvm/runtime/Values" {
                let id = values::resolve(member.name, member.desc)?;
                target.copy_from_slice(&(id as u16).to_be_bytes());
                profile = profile.max(if id >= values::BASE + 16 { 4 } else { 3 });
                calls = true;
                continue;
            }
            if member.owner == class.name() {
                if member.name.starts_with(b"<") {
                    return Err(Signature);
                }
                let callee = class.method(0, member.name, member.desc)?;
                let slot = if let Some(i) = methods[..count].iter().position(|f| f.id == callee.id)
                {
                    i
                } else {
                    if count == METHODS {
                        return Err(MethodLimit);
                    }
                    methods[count] = callee;
                    count += 1;
                    count - 1
                };
                calls = true;
                target.copy_from_slice(&((CALL | slot) as u16).to_be_bytes());
                continue;
            }
            let id = match (member.owner, member.name, member.desc) {
                (b"dev/birchvm/hardware/Gpio", b"write", b"(II)V") => GPIO,
                (b"dev/birchvm/hardware/Time", b"sleep", b"(I)V") => SLEEP,
                (b"dev/birchvm/hardware/Uart", b"write", b"(I)V") => UART,
                (b"dev/birchvm/hardware/Pwm", b"write", b"(II)V") => PWM,
                (b"dev/birchvm/hardware/I2c", b"write", b"(II)V") => I2C,
                (b"dev/birchvm/hardware/I2c", b"scan", b"()V") => SCAN,
                (b"dev/birchvm/hardware/Wifi", b"connect", b"()V") => WIFI,
                (b"dev/birchvm/hardware/Wifi", b"join", b"()I") => JOIN,
                (b"dev/birchvm/hardware/Wifi", b"ipOctet", b"(I)I") => IP,
                (b"dev/birchvm/hardware/Panel", b"read", b"(I)I") => PANEL,
                (b"dev/birchvm/hardware/Udp", b"send", b"(I)V") => UDP,
                _ => return Err(ExternalCall),
            };
            target.copy_from_slice(&(id as u16).to_be_bytes());
            out[10 + (id - 1) / 8] |= 1 << ((id - 1) % 8);
        }
        index += 1;
    }
    let table = if calls { ENTRY * count } else { 0 };
    if n + table + 4 > MAX_IMAGE {
        return Err(ImageFormat);
    }
    let buf = out.get_mut(..n + table + 4).ok_or(ImageFormat)?;
    if calls {
        buf[5] = profile;
        buf[6] = count as u8;
        buf.copy_within(HEADER..n, HEADER + table);
        let mut end = 0;
        for (row, m) in buf[HEADER..HEADER + table]
            .as_chunks_mut::<ENTRY>()
            .0
            .iter_mut()
            .zip(methods)
        {
            end += m.code.len();
            row[..2].copy_from_slice(&(end as u16).to_be_bytes());
            row[2..].copy_from_slice(&[
                m.locals as u8,
                m.stack as u8,
                m.args as u8,
                u8::from(m.returns == Kind::Int),
            ]);
        }
        n += table;
    } else {
        buf[6] = main.locals as u8;
        buf[7] = main.stack as u8;
    }
    buf[8..10].copy_from_slice(&((n - HEADER) as u16).to_be_bytes());
    let sum = crc(&buf[..n]);
    buf[n..].copy_from_slice(&sum.to_be_bytes());
    Image::parse(buf)?;
    Ok(buf)
}

#[derive(Clone, Copy, Default)]
struct Body<'a> {
    code: &'a [u8],
    locals: usize,
    stack: usize,
    args: u8,
    result: u8,
}

/// A validated, borrowed image. No runtime class path is needed.
pub struct Image<'a> {
    methods: [Body<'a>; METHODS],
    count: usize,
    profile: u8,
}

impl<'a> Image<'a> {
    /// Validate the complete method directory and every method before execution.
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if !(17..=MAX_IMAGE).contains(&bytes.len())
            || &bytes[..5] != b"BVM1\x01"
            || bytes[11] & !15 != 0
        {
            return Err(ImageFormat);
        }
        let end = bytes.len() - 4;
        if u16::from_be_bytes([bytes[8], bytes[9]]) as usize != end - HEADER
            || crc(&bytes[..end]).to_be_bytes() != bytes[end..]
        {
            return Err(ImageFormat);
        }
        let mut methods = [Body::default(); METHODS];
        let count = match bytes[5] {
            1 => {
                methods[0] = Body {
                    code: &bytes[HEADER..end],
                    locals: bytes[6] as usize,
                    stack: bytes[7] as usize,
                    ..Body::default()
                };
                1
            }
            2..=4 if bytes[7] == 0 && (1..=METHODS).contains(&(bytes[6] as usize)) => {
                let count = bytes[6] as usize;
                let start = HEADER + count * ENTRY;
                let code = bytes.get(start..end).ok_or(ImageFormat)?;
                let mut from = 0;
                for (m, row) in methods
                    .iter_mut()
                    .zip(bytes[HEADER..start].as_chunks::<ENTRY>().0)
                {
                    let to = u16::from_be_bytes([row[0], row[1]]) as usize;
                    *m = Body {
                        code: code.get(from..to).ok_or(ImageFormat)?,
                        locals: row[2] as usize,
                        stack: row[3] as usize,
                        args: row[4],
                        result: row[5],
                    };
                    from = to;
                }
                if from != code.len() || methods[0].args != 0 || methods[0].result != 0 {
                    return Err(ImageFormat);
                }
                count
            }
            _ => return Err(ImageFormat),
        };
        let image = Self {
            methods,
            count,
            profile: bytes[5],
        };
        let mut mask = 0;
        for m in &image.methods[..count] {
            if m.code.is_empty()
                || m.locals > 16
                || m.stack > 16
                || m.args as usize > m.locals
                || m.result > 1
            {
                return Err(ImageFormat);
            }
        }
        for m in &image.methods[..count] {
            mask |= image.verify(m)?;
        }
        if mask != u16::from_le_bytes([bytes[10], bytes[11]]) {
            return Err(ImageFormat);
        }
        Ok(image)
    }

    fn verify(&self, m: &Body<'_>) -> Result<u16> {
        decode::validate(m.code, &[])?;
        let mut depth = [u8::MAX; MAX_CODE];
        let mut assigned = [0u16; MAX_CODE];
        depth[0] = 0;
        assigned[0] = ((1u32 << m.args) - 1) as u16;
        let mut mask = 0;
        loop {
            let mut r = Reader::new(m.code);
            let mut changed = false;
            while r.pos < m.code.len() {
                let pc = r.pos;
                let op = decode::decode(&mut r, 0, |_| {})?;
                let (pops, pushes) = match op.byte {
                    0 | 0x84 | 0xa7 => (0, 0),
                    0xb1 | 0xac => {
                        if u8::from(op.byte == 0xac) != m.result {
                            return Err(Return);
                        }
                        (m.result, 0)
                    }
                    0x57 => (1, 0),
                    0x74 => (1, 1),
                    0x59 if self.profile >= 3 => (1, 2),
                    0x5c if self.profile >= 3 => (2, 4),
                    0x5f if self.profile >= 3 => (2, 2),
                    0x91 | 0x92 if self.profile >= 3 => (1, 1),
                    0xb2 if self.profile >= 2 && op.arg < LCD_FIELDS.len() => (0, 1),
                    0xb3 if self.profile >= 2 && op.arg < LCD_FIELDS.len() => (1, 0),
                    0xb8 if self.profile >= 3 && (values::BASE..CALL).contains(&op.arg) => {
                        if self.profile < 4 && op.arg >= values::BASE + 16 {
                            return Err(ImageFormat);
                        }
                        values::effect(op.arg)?
                    }
                    0xb8 if (board::BASE..values::BASE).contains(&op.arg) => {
                        mask |= 1 << (BOARD - 1);
                        let (_, pops, pushes) = board::decode(op.arg)?;
                        (pops, pushes)
                    }
                    0xb8 if self.profile >= 2 && (CALL..CALL + self.count).contains(&op.arg) => {
                        let target = self.methods[op.arg - CALL];
                        (target.args, target.result)
                    }
                    2..=8 | 0x10 | 0x11 | 0x15 | 0x1a..=0x1d => (0, 1),
                    0x36 | 0x3b..=0x3e | 0x99..=0x9e => (1, 0),
                    0x9f..=0xa4 => (2, 0),
                    0x60 | 0x64 | 0x68 | 0x6c | 0x70 | 0x7e => (2, 1),
                    0xb8 if (GPIO..=PANEL).contains(&op.arg) => {
                        mask |= 1 << (op.arg - 1);
                        (
                            match op.arg {
                                GPIO | PWM | I2C => 2,
                                WIFI | SCAN | JOIN => 0,
                                _ => 1,
                            },
                            u8::from(matches!(op.arg, JOIN | IP | PANEL)),
                        )
                    }
                    byte => return Err(UnsupportedOpcode { pc, byte }),
                };
                if depth[pc] == u8::MAX {
                    continue;
                }
                let mut init = assigned[pc];
                let index = match op.byte {
                    0x1a..=0x1d => Some(usize::from(op.byte - 0x1a)),
                    0x3b..=0x3e => Some(usize::from(op.byte - 0x3b)),
                    0x15 | 0x36 | 0x84 => Some(op.arg),
                    _ => None,
                };
                if let Some(i) = index {
                    if i >= m.locals {
                        return Err(Local);
                    }
                    if op.byte == 0x36 || (0x3b..=0x3e).contains(&op.byte) {
                        init |= 1 << i
                    } else if init & (1 << i) == 0 {
                        return Err(Local);
                    }
                }
                let next = depth[pc].checked_sub(pops).ok_or(OperandStack)? + pushes;
                if next as usize > m.stack {
                    return Err(OperandStack);
                }
                let mut propagate = |to: usize| -> Result<()> {
                    if to >= m.code.len() {
                        return Err(Branch);
                    }
                    if depth[to] == u8::MAX {
                        depth[to] = next;
                        assigned[to] = init;
                        changed = true;
                    } else if depth[to] != next {
                        return Err(OperandStack);
                    } else if assigned[to] & init != assigned[to] {
                        assigned[to] &= init;
                        changed = true;
                    }
                    Ok(())
                };
                if (0x99..=0xa7).contains(&op.byte) {
                    propagate(op.arg)?
                }
                if matches!(op.byte, 0xb1 | 0xac) && next != 0 {
                    return Err(Return);
                }
                if !matches!(op.byte, 0xa7 | 0xb1 | 0xac) {
                    propagate(r.pos)?
                }
            }
            if !changed {
                break;
            }
        }
        Ok(mask)
    }

    /// The caller retains its operand prefix, locals and resume PC across calls.
    pub fn execute(&self, platform: &mut impl Platform, steps: usize) -> Result<()> {
        #[derive(Default, Clone, Copy)]
        struct Frame {
            local_refs: [bool; 16],
            stack_refs: [bool; 16],
            locals: [i32; 16],
            stack: [i32; 16],
            sp: usize,
            method: usize,
            pc: usize,
        }
        let mut frames = [Frame::default(); FRAMES];
        let mut lcd = [0; LCD_FIELDS.len()];
        let mut arena = values::Arena::new();
        let mut depth = 0;
        for _ in 0..steps {
            let frame = &frames[depth];
            let mut r = Reader {
                data: self.methods[frame.method].code,
                pos: frame.pc,
            };
            let op = decode::decode(&mut r, 0, |_| {})?;
            if op.byte == 0xb8 && (values::BASE..CALL).contains(&op.arg) {
                let (pops, _) = values::effect(op.arg)?;
                if arena.needs_gc(op.arg, &frame.stack[frame.sp - pops as usize..frame.sp]) {
                    arena.collect(frames[..=depth].iter().flat_map(|f| {
                        f.locals
                            .iter()
                            .zip(f.local_refs)
                            .chain(f.stack.iter().zip(f.stack_refs).take(f.sp))
                            .filter_map(|(&value, is_ref)| is_ref.then_some(value))
                    }));
                }
            }
            let frame = &mut frames[depth];
            let tags = &mut frame.stack_refs;
            let locals = &mut frame.locals;
            let s = &mut frame.stack;
            let mut sp = frame.sp;
            let a = op.arg;
            match op.byte {
                0 => (),
                2..=8 | 0x10 | 0x11 | 0x15 | 0x1a..=0x1d => {
                    tags[sp] = match op.byte {
                        0x15 => frame.local_refs[a],
                        0x1a..=0x1d => frame.local_refs[(op.byte - 0x1a) as usize],
                        _ => false,
                    };
                    s[sp] = match op.byte {
                        2..=8 => i32::from(op.byte) - 3,
                        0x15 => locals[a],
                        0x1a..=0x1d => locals[(op.byte - 0x1a) as usize],
                        _ => a as i32,
                    };
                    sp += 1;
                }
                0x36 | 0x3b..=0x3e => {
                    sp -= 1;
                    let i = if op.byte == 0x36 {
                        a
                    } else {
                        (op.byte - 0x3b) as usize
                    };
                    locals[i] = s[sp];
                    frame.local_refs[i] = tags[sp];
                }
                0x60 | 0x64 | 0x68 | 0x6c | 0x70 | 0x7e => {
                    sp -= 1;
                    tags[sp - 1] = false;
                    s[sp - 1] = crate::engine::binary(op.byte, s[sp - 1], s[sp])?;
                }
                0x84 => locals[a] = locals[a].wrapping_add(op.delta),
                0x99..=0xa4 => {
                    let rhs = if op.byte >= 0x9f {
                        sp -= 1;
                        s[sp]
                    } else {
                        0
                    };
                    sp -= 1;
                    let lhs = s[sp];
                    if match (op.byte - 0x99) % 6 {
                        0 => lhs == rhs,
                        1 => lhs != rhs,
                        2 => lhs < rhs,
                        3 => lhs >= rhs,
                        4 => lhs > rhs,
                        _ => lhs <= rhs,
                    } {
                        r.pos = a
                    }
                }
                0xa7 => r.pos = a,
                0x57 => sp -= 1,
                0x59 | 0x5c => {
                    let n = if op.byte == 0x59 { 1 } else { 2 };
                    tags.copy_within(sp - n..sp, sp);
                    s.copy_within(sp - n..sp, sp);
                    sp += n;
                }
                0x5f => {
                    tags.swap(sp - 1, sp - 2);
                    s.swap(sp - 1, sp - 2);
                }
                0x91 => s[sp - 1] = s[sp - 1] as i8 as i32,
                0x92 => s[sp - 1] = s[sp - 1] as u16 as i32,
                0xb2 => {
                    tags[sp] = false;
                    s[sp] = lcd[a];
                    sp += 1;
                }
                0xb3 => {
                    sp -= 1;
                    lcd[a] = s[sp];
                }
                0x74 => s[sp - 1] = s[sp - 1].wrapping_neg(),
                0xb8 if a >= CALL => {
                    let method = a - CALL;
                    let argc = self.methods[method].args as usize;
                    let mut child = Frame {
                        method,
                        ..Frame::default()
                    };
                    child.local_refs[..argc].copy_from_slice(&tags[sp - argc..sp]);
                    child.locals[..argc].copy_from_slice(&s[sp - argc..sp]);
                    frame.sp = sp - argc;
                    frame.pc = r.pos;
                    depth += 1;
                    *frames.get_mut(depth).ok_or(FrameLimit)? = child;
                    continue;
                }
                0xb8 if a >= values::BASE => {
                    let (pops, pushes) = values::effect(a)?;
                    let start = sp - pops as usize;
                    let result = arena.invoke(a, &s[start..sp])?;
                    sp = start;
                    if pushes != 0 {
                        tags[sp] = matches!(a - values::BASE, 0 | 1 | 7..=12 | 16 | 19);
                        s[sp] = result;
                        sp += 1;
                    }
                }
                0xb8 if a >= board::BASE => {
                    let (operation, pops, pushes) = board::decode(a)?;
                    let start = sp - pops as usize;
                    let result = platform.device(operation, &s[start..sp])?;
                    sp = start;
                    if pushes != 0 {
                        tags[sp] = false;
                        s[sp] = result;
                        sp += 1;
                    }
                }
                0xb8 if a == JOIN => {
                    tags[sp] = false;
                    s[sp] = i32::from(platform.join()?);
                    sp += 1;
                }
                0xb8 if a == PANEL => s[sp - 1] = i32::from(platform.panel(s[sp - 1])?),
                0xb8 if a == IP => s[sp - 1] = i32::from(platform.ip_octet(s[sp - 1])?),
                0xb8 if a == WIFI => platform.wifi()?,
                0xb8 if a == SCAN => platform.scan()?,
                0xb8 => {
                    sp -= 1;
                    match a {
                        GPIO => {
                            sp -= 1;
                            platform.write(s[sp], s[sp + 1])?
                        }
                        PWM => {
                            sp -= 1;
                            platform.pwm(s[sp], s[sp + 1])?
                        }
                        I2C => {
                            sp -= 1;
                            platform.i2c(s[sp], s[sp + 1])?
                        }
                        UDP => platform.udp(s[sp])?,
                        SLEEP => platform.sleep(s[sp])?,
                        UART => platform.uart(s[sp])?,
                        _ => return Err(ExternalCall),
                    }
                }
                0xac | 0xb1 => {
                    if depth == 0 {
                        return Ok(());
                    }
                    let value = s[0];
                    let is_ref = tags[0];
                    depth -= 1;
                    if op.byte == 0xac {
                        let caller = &mut frames[depth];
                        caller.stack_refs[caller.sp] = is_ref;
                        caller.stack[caller.sp] = value;
                        caller.sp += 1;
                    }
                    continue;
                }
                _ => return Err(ImageFormat),
            }
            frame.pc = r.pos;
            frame.sp = sp;
        }
        Err(StepLimit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_preserves_suspended_operand_and_ignores_integer_alias() {
        struct Capture([i32; 2], usize);
        impl Platform for Capture {
            fn write(&mut self, _: i32, _: i32) -> Result<()> {
                Err(Platform)
            }
            fn sleep(&mut self, _: i32) -> Result<()> {
                Err(Platform)
            }
            fn uart(&mut self, n: i32) -> Result<()> {
                self.0[self.1] = n;
                self.1 += 1;
                Ok(())
            }
        }
        let mut methods = [Body::default(); METHODS];
        methods[0] = Body {
            code: &[
                4, 0xb8, 0x40, 0, 0x57, // discard array handle 1
                4, 0x3b, // integer 1 in a local must not retain it
                4, 0xb8, 0x40, 0, 0x59, 3, 0x10, 42, 0xb8, 0x40, 5, // array[0] = 42
                0xb8, 0x80, 1, // collect in child with array only on caller's stack
                3, 0xb8, 0x40, 3, 0xb8, 0, 3, 0xb1,
            ],
            locals: 1,
            stack: 4,
            ..Body::default()
        };
        methods[1] = Body {
            code: &[0xb8, 0x40, 21, 0xb8, 0x40, 23, 0xb8, 0, 3, 0xb1],
            stack: 1,
            ..Body::default()
        };
        let image = Image {
            methods,
            count: 2,
            profile: 4,
        };
        for m in &image.methods[..2] {
            image.verify(m).unwrap();
        }
        let mut capture = Capture([0; 2], 0);
        image.execute(&mut capture, 100).unwrap();
        assert_eq!(capture.0, [1, 42]);
    }

    #[test]
    fn validate_directory_and_call_contracts() {
        // main() calls value() and discards its result.
        let mut bytes = [
            66, 86, 77, 49, 1, 2, 2, 0, 0, 19, 0, 0, 0, 5, 0, 1, 0, 0, 0, 7, 0, 1, 0, 1, 0xb8,
            0x80, 1, 0x57, 0xb1, 4, 0xac, 0, 0, 0, 0,
        ];
        let seal = |data: &mut [u8]| {
            let end = data.len() - 4;
            let sum = crc(&data[..end]);
            data[end..].copy_from_slice(&sum.to_be_bytes());
        };
        seal(&mut bytes);
        Image::parse(&bytes).unwrap();
        for (index, value) in [
            (6, 0),
            (6, 33),
            (7, 1),
            (13, 0),
            (13, 7),
            (19, 6),
            (19, 8),
            (17, 1),
            (20, 17),
            (21, 17),
            (22, 1),
            (23, 2),
            (26, 2),
            (30, 0xb1),
        ] {
            let mut bad = bytes;
            bad[index] = value;
            seal(&mut bad);
            assert!(Image::parse(&bad).is_err(), "offset {index}");
        }
        bytes[20] = 1;
        bytes[22] = 1;
        seal(&mut bytes);
        assert_eq!(Image::parse(&bytes).err(), Some(OperandStack));
    }
}
