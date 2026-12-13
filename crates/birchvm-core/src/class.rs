use crate::heap::Kind;
use crate::{Error::*, Result};

#[derive(Clone, Copy)]
pub(crate) struct Reader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.pos.checked_add(n).ok_or(Format)?;
        let bytes = self.data.get(self.pos..end).ok_or(Truncated(self.pos))?;
        self.pos = end;
        Ok(bytes)
    }
    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn short(&mut self) -> Result<usize> {
        Ok(u16::from_be_bytes(self.array()?) as usize)
    }
    pub fn int(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.array()?))
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| Format)
    }
    fn block(&mut self) -> Result<&'a [u8]> {
        let n = self.int()? as u32;
        self.take(usize::try_from(n).map_err(|_| Format)?)
    }
    fn end(&self) -> Result<()> {
        if self.pos == self.data.len() {
            Ok(())
        } else {
            Err(Format)
        }
    }
}

pub const METHODS: usize = 128;

/// Borrowed Java 8 class with fixed-capacity constant pool and method indices.
pub struct Class<'a> {
    data: &'a [u8],
    pool: [usize; 1024],
    methods: [usize; METHODS],
    name: &'a [u8],
}

#[derive(Clone, Copy)]
pub(crate) struct Method<'a> {
    pub code: &'a [u8],
    pub locals: usize,
    pub stack: usize,
    pub args: usize,
    pub params: &'a [u8],
    pub returns: Kind,
    pub id: usize,
}

impl<'a> Class<'a> {
    /// Index a single ordinary class. Names and descriptors are compared as raw bytes.
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        if r.take(4)? != b"\xca\xfe\xba\xbe" || r.int()? != 52 {
            return Err(Format);
        }
        let mut class = Self {
            data,
            pool: [0; 1024],
            methods: [0; METHODS],
            name: &[],
        };
        let count = r.short()?;
        if count == 0 || count > class.pool.len() {
            return Err(PoolLimit);
        }
        let mut i = 1;
        while i < count {
            class.pool[i] = r.pos;
            let size = match r.byte()? {
                1 => r.short()?,
                3 | 4 | 9..=12 | 18 => 4,
                5 | 6 => {
                    i += 1;
                    if i >= count {
                        return Err(Format);
                    }
                    8
                }
                7 | 8 | 16 => 2,
                15 => 3,
                _ => return Err(Format),
            };
            r.take(size)?;
            i += 1;
        }
        let flags = r.short()?;
        class.name = class.class_name(r.short()?)?;
        if flags & 0x200 != 0
            || class.class_name(r.short()?)? != b"java/lang/Object"
            || r.short()? != 0
        {
            return Err(UnsupportedClass);
        }
        for _ in 0..r.short()? {
            r.take(6)?;
            class.attributes(&mut r)?;
        }
        let count = r.short()?;
        if count > METHODS {
            return Err(MethodLimit);
        }
        for i in 0..count {
            class.methods[i] = r.pos;
            r.short()?;
            if class.utf(r.short()?)? == b"<clinit>" {
                return Err(UnsupportedClass);
            }
            class.utf(r.short()?)?;
            class.attributes(&mut r)?;
        }
        class.attributes(&mut r)?;
        r.end()?;
        Ok(class)
    }

    fn attributes(&self, r: &mut Reader<'a>) -> Result<Option<&'a [u8]>> {
        let mut code = None;
        for _ in 0..r.short()? {
            let name = self.utf(r.short()?)?;
            let bytes = r.block()?;
            if name == b"Code" && code.replace(bytes).is_some() {
                return Err(Format);
            }
        }
        Ok(code)
    }
    fn entry(&self, index: usize, tag: u8) -> Result<Reader<'a>> {
        let pos = *self.pool.get(index).ok_or(PoolIndex(index))?;
        let mut r = Reader {
            data: self.data,
            pos,
        };
        if pos == 0 || r.byte()? != tag {
            return Err(PoolIndex(index));
        }
        Ok(r)
    }
    fn utf(&self, index: usize) -> Result<&'a [u8]> {
        let mut r = self.entry(index, 1)?;
        let n = r.short()?;
        r.take(n)
    }
    fn class_name(&self, index: usize) -> Result<&'a [u8]> {
        self.utf(self.entry(index, 7)?.short()?)
    }
    /// Internal class name in class-file modified UTF-8.
    pub fn name(&self) -> &'a [u8] {
        self.name
    }
    pub(crate) fn integer(&self, index: usize) -> Result<i32> {
        self.entry(index, 3)?.int()
    }
    pub(crate) fn resolve(&self, index: usize) -> Result<Method<'a>> {
        let mut reference = self.entry(index, 10)?;
        if self.class_name(reference.short()?)? != self.name {
            return Err(ExternalCall);
        }
        let mut pair = self.entry(reference.short()?, 12)?;
        self.method(self.utf(pair.short()?)?, self.utf(pair.short()?)?)
    }
    pub(crate) fn method(&self, name: &[u8], descriptor: &[u8]) -> Result<Method<'a>> {
        for (id, &pos) in self.methods.iter().enumerate() {
            if pos == 0 {
                break;
            }
            let mut r = Reader {
                data: self.data,
                pos,
            };
            let flags = r.short()?;
            let candidate = self.utf(r.short()?)?;
            let signature = self.utf(r.short()?)?;
            if candidate != name || signature != descriptor {
                continue;
            }
            if flags & (0x8 | 0x20 | 0x100 | 0x400) != 8 {
                return Err(Signature);
            }
            let mut rest = signature.strip_prefix(b"(").ok_or(Signature)?;
            let mut args = 0;
            while !rest.starts_with(b")") {
                if Kind::read(&mut rest)? == Kind::Void || args >= 255 {
                    return Err(Signature);
                }
                args += 1;
            }
            let params = &signature[1..signature.len() - rest.len()];
            rest = &rest[1..];
            let returns = Kind::read(&mut rest)?;
            if !rest.is_empty() {
                return Err(Signature);
            }
            let mut c = Reader::new(self.attributes(&mut r)?.ok_or(Format)?);
            let stack = c.short()?;
            let locals = c.short()?;
            let code = c.block()?;
            if !(1..=65535).contains(&code.len()) || locals < args || c.short()? != 0 {
                return Err(Format);
            }
            self.attributes(&mut c)?;
            c.end()?;
            return Ok(Method {
                code,
                locals,
                stack,
                args,
                params,
                returns,
                id,
            });
        }
        Err(MissingMethod)
    }
}
