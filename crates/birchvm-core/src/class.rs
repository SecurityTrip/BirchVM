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
    pub(crate) parent: &'a [u8],
    pub(crate) flags: usize,
    pub(crate) has_defaults: bool,
    pub(crate) interfaces: &'a [u8],
    pub(crate) fields: Reader<'a>,
}

#[derive(Clone, Copy)]
pub(crate) struct Method<'a> {
    pub handlers: &'a [u8],
    pub initializer: bool,
    pub code: &'a [u8],
    pub locals: usize,
    pub stack: usize,
    pub args: usize,
    pub params: &'a [u8],
    pub returns: Kind<'a>,
    pub owner: usize,
    pub flags: usize,
    pub id: usize,
}

impl<'a> Class<'a> {
    /// Index a class or interface. Names and descriptors are compared as raw bytes.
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
            parent: &[],
            flags: 0,
            has_defaults: false,
            interfaces: &[],
            fields: r,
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
        class.flags = flags;
        class.parent = class.class_name(r.short()?)?;
        let n = r.short()?;
        if n > 32 {
            return Err(ClassLimit);
        }
        class.interfaces = r.take(n * 2)?;
        class.fields = r;
        for _ in 0..r.short()? {
            class.field(&mut r)?;
        }
        let count = r.short()?;
        if count > METHODS {
            return Err(MethodLimit);
        }
        for i in 0..count {
            class.methods[i] = r.pos;
            let access = r.short()?;
            class.has_defaults |= flags & 0x200 != 0 && access & (0x8 | 0x400) == 0;
            class.utf(r.short()?)?;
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
    pub(crate) fn class_name(&self, index: usize) -> Result<&'a [u8]> {
        self.utf(self.entry(index, 7)?.short()?)
    }
    /// Internal class name in class-file modified UTF-8.
    pub fn name(&self) -> &'a [u8] {
        self.name
    }
    pub(crate) fn literal(&self, index: usize) -> Result<&'a str> {
        let bytes = self.utf(self.entry(index, 8)?.short()?)?;
        let text = core::str::from_utf8(bytes).map_err(|_| UnsupportedClass)?;
        if bytes.contains(&0) || text.chars().any(|c| c.len_utf16() != 1) {
            return Err(UnsupportedClass);
        }
        Ok(text)
    }
    pub(crate) fn integer(&self, index: usize) -> Result<i32> {
        self.entry(index, 3)?.int()
    }
    pub(crate) fn field(&self, r: &mut Reader<'a>) -> Result<Field<'a>> {
        let flags = r.short()?;
        let name = self.utf(r.short()?)?;
        let desc = self.utf(r.short()?)?;
        let mut rest = desc;
        let kind = Kind::read(&mut rest)?;
        if !rest.is_empty() || kind == Kind::Void {
            return Err(Signature);
        }
        let mut constant = None;
        for _ in 0..r.short()? {
            let attr = self.utf(r.short()?)?;
            let data = r.block()?;
            if attr == b"ConstantValue" {
                if data.len() != 2 || kind != Kind::Int || constant.is_some() {
                    return Err(Format);
                }
                constant = Some(self.integer(Reader::new(data).short()?)?);
            }
        }
        Ok(Field {
            name,
            desc,
            kind,
            is_static: flags & 8 != 0,
            constant,
        })
    }
    pub(crate) fn member(&self, index: usize, opcode: u8) -> Result<Member<'a>> {
        let tag = match opcode {
            0xb2..=0xb5 => 9,
            0xb9 => 11,
            0xb7 | 0xb8 if self.entry(index, 11).is_ok() => 11,
            _ => 10,
        };
        let mut reference = self.entry(index, tag)?;
        let owner = self.class_name(reference.short()?)?;
        let mut pair = self.entry(reference.short()?, 12)?;
        Ok(Member {
            owner,
            name: self.utf(pair.short()?)?,
            desc: self.utf(pair.short()?)?,
            interface: tag == 11,
        })
    }
    pub(crate) fn method(
        &self,
        owner: usize,
        name: &[u8],
        descriptor: &[u8],
    ) -> Result<Method<'a>> {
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
            if flags & (0x20 | 0x100) != 0 {
                return Err(Signature);
            }
            let mut rest = signature.strip_prefix(b"(").ok_or(Signature)?;
            let mut args = usize::from(flags & 8 == 0);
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
            if flags & 0x400 != 0 {
                return Ok(Method {
                    handlers: &[],
                    initializer: false,
                    code: &[],
                    locals: 0,
                    stack: 0,
                    args,
                    params,
                    returns,
                    id,
                    owner,
                    flags,
                });
            }
            let mut c = Reader::new(self.attributes(&mut r)?.ok_or(Format)?);
            let stack = c.short()?;
            let locals = c.short()?;
            let code = c.block()?;
            if !(1..=65535).contains(&code.len()) || locals < args {
                return Err(Format);
            }
            let count = c.short()?;
            let handlers = c.take(count * 8)?;
            for h in handlers.as_chunks::<8>().0 {
                let ty = u16::from_be_bytes([h[6], h[7]]);
                if ty != 0 {
                    self.class_name(ty as usize)?;
                }
            }
            self.attributes(&mut c)?;
            c.end()?;
            return Ok(Method {
                handlers,
                initializer: name == b"<clinit>",
                code,
                locals,
                stack,
                args,
                params,
                returns,
                id,
                owner,
                flags,
            });
        }
        Err(MissingMethod)
    }
}

pub(crate) struct Member<'a> {
    pub owner: &'a [u8],
    pub name: &'a [u8],
    pub desc: &'a [u8],
    pub interface: bool,
}
pub(crate) struct Field<'a> {
    pub name: &'a [u8],
    pub desc: &'a [u8],
    pub kind: Kind<'a>,
    pub is_static: bool,
    pub constant: Option<i32>,
}
