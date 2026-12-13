use crate::{
    Class,
    Error::*,
    Result,
    class::{Member, Method, Reader},
    heap::{Heap, Kind, Slot},
};

pub const CLASSES: usize = 32;
const FIELDS: usize = 256;
pub const OBJECT: &[u8] = b"java/lang/Object";

#[derive(Default, Clone, Copy)]
struct Layout {
    parent: Option<usize>,
    types: u32,
    inherited: usize,
    size: usize,
    static_base: usize,
}

/// Per-execution linkage. A type mask includes the class, its ancestors and all interfaces.
pub struct Runtime<'a> {
    pub classes: &'a [Class<'a>],
    layout: [Layout; CLASSES],
    pub statics: [Slot; FIELDS],
    started: u32,
}

pub struct Location<'a> {
    pub owner: usize,
    pub index: usize,
    pub kind: Kind<'a>,
}

impl Runtime<'_> {
    pub fn id(&self, name: &[u8]) -> Result<usize> {
        self.classes
            .iter()
            .position(|c| c.name() == name)
            .ok_or(ExternalCall)
    }
    fn subtype(&self, actual: usize, declared: usize) -> bool {
        self.layout
            .get(actual)
            .is_some_and(|l| l.types & (1 << declared) != 0)
    }
    pub fn receiver(&self, heap: &Heap, reference: Slot, declared: usize) -> Result<usize> {
        let id = heap.actual(reference)?;
        if !self.subtype(id, declared) {
            return Err(TypeMismatch);
        }
        Ok(id)
    }
    pub fn matches(&self, heap: &Heap, value: Slot, name: &[u8]) -> Result<bool> {
        value.reference()?;
        if value == Slot::Null {
            return Ok(false);
        }
        if name == OBJECT {
            return Ok(true);
        }
        if name.starts_with(b"[") {
            let mut rest = name;
            let Kind::Array(tag) = Kind::read(&mut rest)? else {
                return Err(Signature);
            };
            return Ok(rest.is_empty() && heap.tag(value)? == tag);
        }
        let id = self.id(name)?;
        Ok(heap.tag(value)? < 0 && self.subtype(heap.actual(value)?, id))
    }
    pub fn check(&self, heap: &Heap, value: Slot, kind: Kind) -> Result<()> {
        match (value, kind) {
            (Slot::Int(_), Kind::Int) | (Slot::Null, Kind::Array(_) | Kind::Object(_)) => Ok(()),
            (Slot::Ref(_), Kind::Array(k)) if heap.tag(value)? == k => Ok(()),
            (Slot::Ref(_), Kind::Object(name)) if self.matches(heap, value, name)? => Ok(()),
            _ => Err(TypeMismatch),
        }
    }
    pub fn size(&self, id: usize) -> Result<usize> {
        if self.classes[id].flags & 0x600 != 0 {
            return Err(UnsupportedClass);
        }
        Ok(self.layout[id].size)
    }
    pub fn needs_init(&self, id: usize) -> bool {
        self.started & (1 << id) == 0
    }
}

impl<'a> Runtime<'a> {
    pub fn link(classes: &'a [Class<'a>]) -> Result<Self> {
        if classes.is_empty() || classes.len() > CLASSES {
            return Err(ClassLimit);
        }
        let mut rt = Self {
            classes,
            layout: [Layout::default(); CLASSES],
            statics: [Slot::Empty; FIELDS],
            started: 0,
        };
        let mut fields = 0;
        let mut next_static = 0;
        let mut edges = [0u32; CLASSES];
        for (i, c) in classes.iter().enumerate() {
            if c.name() == OBJECT || rt.id(c.name())? != i {
                return Err(DuplicateClass);
            }
            if c.parent != OBJECT {
                let p = rt.id(c.parent)?;
                if classes[p].flags & 0x210 != 0 || c.flags & 0x200 != 0 {
                    return Err(UnsupportedClass);
                }
                rt.layout[i].parent = Some(p);
                edges[i] |= 1 << p;
            }
            let mut interfaces = Reader::new(c.interfaces);
            while interfaces.pos < c.interfaces.len() {
                let id = rt.id(c.class_name(interfaces.short()?)?)?;
                if classes[id].flags & 0x200 == 0 {
                    return Err(UnsupportedClass);
                }
                edges[i] |= 1 << id;
            }
            let mut r = c.fields;
            let count = r.short()?;
            fields += count;
            if fields > FIELDS {
                return Err(FieldLimit);
            }
            rt.layout[i].static_base = next_static;
            for _ in 0..count {
                let field = c.field(&mut r)?;
                if field.is_static {
                    rt.statics[next_static] = if field.kind == Kind::Int {
                        Slot::Int(field.constant.unwrap_or(0))
                    } else {
                        Slot::Null
                    };
                    next_static += 1;
                } else {
                    rt.layout[i].size += 1
                }
            }
        }
        // Topological layout avoids host recursion even for circular input.
        let mut done = 0u32;
        for _ in 0..classes.len() {
            let i = (0..classes.len())
                .find(|&i| done & (1 << i) == 0 && edges[i] & !done == 0)
                .ok_or(CircularHierarchy)?;
            let mut types = 1 << i;
            for j in 0..classes.len() {
                if edges[i] & (1 << j) != 0 {
                    types |= rt.layout[j].types
                }
            }
            rt.layout[i].types = types;
            if let Some(p) = rt.layout[i].parent {
                rt.layout[i].inherited = rt.layout[p].size;
                rt.layout[i].size += rt.layout[p].size;
            }
            done |= 1 << i;
        }
        Ok(rt)
    }

    pub fn begin(&mut self, id: usize) -> Result<(Option<usize>, Option<Method<'a>>)> {
        self.started |= 1 << id;
        let init = match self.classes[id].method(id, b"<clinit>", b"()V") {
            Ok(m) if m.flags & (8 | 0x400) == 8 => Some(m),
            Ok(_) => return Err(Signature),
            Err(MissingMethod) => None,
            Err(e) => return Err(e),
        };
        Ok((self.layout[id].parent, init))
    }

    pub fn field(&self, member: &Member, is_static: bool) -> Result<Location<'a>> {
        let mut owner = Some(self.id(member.owner)?);
        while let Some(i) = owner {
            let layout = self.layout[i];
            let mut index = if is_static {
                layout.static_base
            } else {
                layout.inherited
            };
            let class = &self.classes[i];
            let mut r = class.fields;
            for _ in 0..r.short()? {
                let field = class.field(&mut r)?;
                if field.name == member.name && field.desc == member.desc {
                    if field.is_static != is_static {
                        return Err(TypeMismatch);
                    }
                    return Ok(Location {
                        owner: i,
                        index,
                        kind: field.kind,
                    });
                }
                index += usize::from(field.is_static == is_static);
            }
            owner = layout.parent;
        }
        Err(MissingField)
    }

    pub fn lookup(&self, id: usize, name: &[u8], desc: &[u8]) -> Result<Method<'a>> {
        let mut owner = Some(id);
        while let Some(i) = owner {
            match self.classes[i].method(i, name, desc) {
                Err(MissingMethod) if name != b"<init>" => owner = self.layout[i].parent,
                result => return result,
            }
        }
        if self.classes[id].flags & 0x200 != 0 {
            for (i, c) in self.classes.iter().enumerate() {
                if i != id && self.subtype(id, i) {
                    match c.method(i, name, desc) {
                        Err(MissingMethod) => (),
                        result => return result,
                    }
                }
            }
        }
        Err(MissingMethod)
    }

    pub fn declared(&self, member: &Member, opcode: u8) -> Result<Method<'a>> {
        let id = self.id(member.owner)?;
        if member.interface != (self.classes[id].flags & 0x200 != 0)
            || (member.name.starts_with(b"<")
                && !(opcode == 0xb7 && member.name == b"<init>" && member.desc.ends_with(b")V")))
        {
            return Err(Signature);
        }
        let method = self.lookup(id, member.name, member.desc)?;
        if (method.flags & 8 != 0) != (opcode == 0xb8) {
            return Err(Signature);
        }
        Ok(method)
    }
}
