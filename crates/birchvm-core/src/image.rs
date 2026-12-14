//! BVM1 single-method image for constrained targets.
//! Linking replaces only the two-byte operands of supported static imports.
use crate::{Class, Error::*, Result, class::Reader, decode, heap::Kind};

/// Includes the 12-byte header and CRC trailer.
pub const MAX_IMAGE: usize = MAX_CODE + HEADER + 4;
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

/// Native calls available to the bounded integer profile.
pub trait Platform {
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
    let m = class.method(0, name.as_bytes(), b"()V")?;
    if m.flags & 8 == 0
        || !m.handlers.is_empty()
        || m.returns != Kind::Void
        || m.code.len() > MAX_CODE
        || m.stack > 16
        || m.locals > 16
    {
        return Err(Signature);
    }
    let n = HEADER + m.code.len();
    let buf = out.get_mut(..n + 4).ok_or(ImageFormat)?;
    buf[..HEADER].copy_from_slice(b"BVM1\x01\x01\0\0\0\0\0\0");
    buf[6] = m.locals as u8;
    buf[7] = m.stack as u8;
    buf[8..10].copy_from_slice(&(m.code.len() as u16).to_be_bytes());
    buf[HEADER..n].copy_from_slice(m.code);
    let mut r = Reader::new(m.code);
    while r.pos < m.code.len() {
        let op = decode::decode(&mut r, 0, |_| {})?;
        if op.byte == 0xb8 {
            let member = class.member(op.arg, op.byte)?;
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
            buf[HEADER + r.pos - 2..HEADER + r.pos].copy_from_slice(&(id as u16).to_be_bytes());
            buf[10 + (id - 1) / 8] |= 1 << ((id - 1) % 8);
        }
    }
    let sum = crc(&buf[..n]);
    buf[n..].copy_from_slice(&sum.to_be_bytes());
    Image::parse(buf)?;
    Ok(buf)
}

/// A validated, borrowed image. No runtime class path is needed.
pub struct Image<'a> {
    code: &'a [u8],
    locals: usize,
    stack: usize,
    imports: u16,
}

impl<'a> Image<'a> {
    /// Validate layout, version, checksum, import mask and integer control flow.
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if !(17..=MAX_IMAGE).contains(&bytes.len())
            || &bytes[..6] != b"BVM1\x01\x01"
            || bytes[11] & !7 != 0
            || bytes[6] > 16
            || bytes[7] > 16
        {
            return Err(ImageFormat);
        }
        let end = bytes.len() - 4;
        if u16::from_be_bytes([bytes[8], bytes[9]]) as usize != end - HEADER
            || crc(&bytes[..end]).to_be_bytes() != bytes[end..]
        {
            return Err(ImageFormat);
        }
        let image = Self {
            code: &bytes[HEADER..end],
            locals: bytes[6] as usize,
            stack: bytes[7] as usize,
            imports: u16::from_le_bytes([bytes[10], bytes[11]]),
        };
        image.verify()?;
        Ok(image)
    }

    fn verify(&self) -> Result<()> {
        decode::validate(self.code, &[])?;
        let mut depth = [u8::MAX; MAX_CODE];
        let mut assigned = [0u16; MAX_CODE];
        depth[0] = 0;
        let mut mask = 0;
        loop {
            let mut r = Reader::new(self.code);
            let mut changed = false;
            while r.pos < self.code.len() {
                let pc = r.pos;
                let op = decode::decode(&mut r, 0, |_| {})?;
                let (pops, pushes) = match op.byte {
                    0 | 0x84 | 0xa7 | 0xb1 => (0, 0),
                    2..=8 | 0x10 | 0x11 | 0x15 | 0x1a..=0x1d => (0, 1),
                    0x36 | 0x3b..=0x3e | 0x99..=0x9e => (1, 0),
                    0x9f..=0xa4 => (2, 0),
                    0x60 | 0x64 | 0x68 | 0x6c | 0x7e => (2, 1),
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
                    if i >= self.locals {
                        return Err(Local);
                    }
                    if op.byte == 0x36 || (0x3b..=0x3e).contains(&op.byte) {
                        init |= 1 << i
                    } else if init & (1 << i) == 0 {
                        return Err(Local);
                    }
                }
                let next = depth[pc].checked_sub(pops).ok_or(OperandStack)? + pushes;
                if next as usize > self.stack {
                    return Err(OperandStack);
                }
                let mut propagate = |to: usize| -> Result<()> {
                    if to >= self.code.len() {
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
                if !matches!(op.byte, 0xa7 | 0xb1) {
                    propagate(r.pos)?
                }
            }
            if !changed {
                break;
            }
        }
        if mask != self.imports {
            return Err(ImageFormat);
        }
        Ok(())
    }

    /// Run with integer slots, an explicit HAL and a finite instruction budget.
    pub fn execute(&self, platform: &mut impl Platform, steps: usize) -> Result<()> {
        let mut locals = [0i32; 16];
        let mut s = [0i32; 16];
        let mut sp = 0;
        let mut r = Reader::new(self.code);
        for _ in 0..steps {
            let op = decode::decode(&mut r, 0, |_| {})?;
            let a = op.arg;
            match op.byte {
                0 => (),
                2..=8 | 0x10 | 0x11 | 0x15 | 0x1a..=0x1d => {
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
                }
                0x60 | 0x64 | 0x68 | 0x6c | 0x7e => {
                    sp -= 1;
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
                0xb8 if a == JOIN => {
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
                0xb1 => return Ok(()),
                _ => return Err(ImageFormat),
            }
        }
        Err(StepLimit)
    }
}
