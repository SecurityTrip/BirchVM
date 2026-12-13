use crate::{
    Error, Result,
    class::{Class, Method, Reader},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    DivisionByZero,
    NullPointer,
    ArrayBounds,
    NegativeArraySize,
    ClassCast,
    IllegalArgument,
    FrameLimit,
    HeapLimit,
}

impl Fault {
    const ALL: [(Self, Error, &'static [u8]); 8] = [
        (
            Self::DivisionByZero,
            Error::DivisionByZero,
            b"java/lang/ArithmeticException",
        ),
        (
            Self::NullPointer,
            Error::NullPointer,
            b"java/lang/NullPointerException",
        ),
        (
            Self::ArrayBounds,
            Error::ArrayBounds,
            b"java/lang/ArrayIndexOutOfBoundsException",
        ),
        (
            Self::NegativeArraySize,
            Error::NegativeArraySize,
            b"java/lang/NegativeArraySizeException",
        ),
        (
            Self::ClassCast,
            Error::ClassCast,
            b"java/lang/ClassCastException",
        ),
        (
            Self::IllegalArgument,
            Error::IllegalArgument,
            b"java/lang/IllegalArgumentException",
        ),
        (
            Self::FrameLimit,
            Error::FrameLimit,
            b"java/lang/StackOverflowError",
        ),
        (
            Self::HeapLimit,
            Error::HeapLimit,
            b"java/lang/OutOfMemoryError",
        ),
    ];
    pub fn named(name: &[u8]) -> Option<Self> {
        Self::ALL.iter().find(|t| t.2 == name).map(|t| t.0)
    }
    pub fn from_error(error: Error) -> Option<Self> {
        Self::ALL.iter().find(|t| t.1 == error).map(|t| t.0)
    }
    pub fn error(self) -> Error {
        Self::ALL[self as usize].1
    }
    pub fn matches(self, name: &[u8]) -> bool {
        if Self::named(name) == Some(self)
            || matches!(name, b"java/lang/Object" | b"java/lang/Throwable")
        {
            return true;
        }
        match self {
            Self::HeapLimit | Self::FrameLimit => {
                matches!(name, b"java/lang/Error" | b"java/lang/VirtualMachineError")
            }
            _ => {
                matches!(name, b"java/lang/Exception" | b"java/lang/RuntimeException")
                    || (self == Self::ArrayBounds && name == b"java/lang/IndexOutOfBoundsException")
            }
        }
    }
    pub fn handler(self, class: &Class, method: Method, pc: usize) -> Result<Option<usize>> {
        let mut r = Reader::new(method.handlers);
        while r.pos < r.data.len() {
            let range = r.short()?..r.short()?;
            let target = r.short()?;
            let kind = r.short()?;
            if range.contains(&pc) && (kind == 0 || self.matches(class.class_name(kind)?)) {
                return Ok(Some(target));
            }
        }
        Ok(None)
    }
}
