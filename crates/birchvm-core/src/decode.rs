use crate::{Error::*, Result, class::Reader};

pub(crate) struct Op {
    pub byte: u8,
    pub arg: usize,
    pub delta: i32,
    pub count: usize,
}

// Validate all destinations before entering a method. Scratch space is shared
// over time by all calls and never retained on a guest frame.
pub fn validate(code: &[u8], handlers: &[u8]) -> Result<()> {
    let mut starts = [0u8; 8192];
    let mut targets = [0u8; 8192];
    let mut r = Reader::new(code);
    while r.pos < code.len() {
        starts[r.pos / 8] |= 1 << (r.pos % 8);
        decode(&mut r, 0, |pc| targets[pc / 8] |= 1 << (pc % 8))?;
    }
    let boundary = |pc: usize| pc < code.len() && starts[pc / 8] & (1 << (pc % 8)) != 0;
    let mut tables = Reader::new(handlers);
    while tables.pos < handlers.len() {
        let start = tables.short()?;
        let end = tables.short()?;
        let target = tables.short()?;
        tables.short()?;
        if start >= end
            || !boundary(start)
            || (end != code.len() && !boundary(end))
            || !boundary(target)
        {
            return Err(Branch);
        }
    }
    if starts.iter().zip(targets.iter()).any(|(s, t)| t & !s != 0) {
        return Err(Branch);
    }
    Ok(())
}

pub fn decode(r: &mut Reader<'_>, key: i32, mut mark: impl FnMut(usize)) -> Result<Op> {
    let pc = r.pos;
    let size = r.data.len();
    let mut target = |offset: i32| {
        let dest = (pc as i64) + i64::from(offset);
        if dest < 0 || dest >= size as i64 {
            return Err(Branch);
        }
        mark(dest as usize);
        Ok(dest as usize)
    };
    let byte = r.byte()?;
    let mut delta = 0;
    let mut count = 0;
    let arg = match byte {
        0..=8
        | 0x2a..=0x2e
        | 0x33..=0x35
        | 0x4b..=0x4f
        | 0x54..=0x56
        | 0x5a
        | 0x5c
        | 0xb0
        | 0xbe
        | 0xbf
        | 0x1a..=0x1d
        | 0x3b..=0x3e
        | 0x57
        | 0x59
        | 0x5f
        | 0x60
        | 0x64
        | 0x68
        | 0x6c
        | 0x70
        | 0x74
        | 0x78
        | 0x7a
        | 0x7c
        | 0x7e
        | 0x80
        | 0x82
        | 0x91..=0x93
        | 0xac
        | 0xb1 => 0,
        0x10 => r.byte()? as i8 as i32 as usize,
        0x11 => r.short()? as i16 as i32 as usize,
        0x12 | 0x15 | 0x19 | 0x36 | 0x3a | 0xbc => r.byte()? as usize,
        0x13 | 0xb2..=0xb8 | 0xbb | 0xc0 | 0xc1 => r.short()?,
        0xb9 => {
            let index = r.short()?;
            count = r.byte()? as usize;
            if count == 0 || r.byte()? != 0 {
                return Err(Format);
            }
            index
        }
        0x84 => {
            let index = r.byte()?;
            delta = r.byte()? as i8 as i32;
            index as usize
        }
        0x99..=0xa7 | 0xc6 | 0xc7 => target(r.short()? as i16 as i32)?,
        0xc8 => target(r.int()?)?,
        0xaa | 0xab => {
            while !r.pos.is_multiple_of(4) {
                if r.byte()? != 0 {
                    return Err(Format);
                }
            }
            let mut selected = target(r.int()?)?;
            let first = r.int()?;
            if byte == 0xaa {
                let high = r.int()?;
                if high < first {
                    return Err(Format);
                }
                for k in first..=high {
                    let dest = target(r.int()?)?;
                    if k == key {
                        selected = dest
                    }
                }
            } else {
                if first < 0 {
                    return Err(Format);
                }
                let mut last = None;
                for _ in 0..first {
                    let k = r.int()?;
                    if last.is_some_and(|prev| prev >= k) {
                        return Err(Format);
                    }
                    last = Some(k);
                    let dest = target(r.int()?)?;
                    if k == key {
                        selected = dest
                    }
                }
            }
            selected
        }
        _ => return Err(UnsupportedOpcode { pc, byte }),
    };
    Ok(Op {
        byte,
        arg,
        delta,
        count,
    })
}
