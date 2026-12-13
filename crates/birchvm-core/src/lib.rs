#![no_std]
#![forbid(unsafe_code)]
//! Allocation-free interpreter for the BirchVM Java 8 object profile.

mod class;
mod decode;
mod engine;
mod heap;
mod runtime;
pub use class::Class;
pub use engine::Vm;
pub use heap::HeapStatistics;

/// Controlled class loading and execution failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Format,
    Truncated(usize),
    PoolLimit,
    MethodLimit,
    PoolIndex(usize),
    UnsupportedClass,
    ClassLimit,
    DuplicateClass,
    CircularHierarchy,
    FieldLimit,
    MissingField,
    ClassCast,
    Signature,
    ExternalCall,
    MissingMethod,
    UnsupportedOpcode { pc: usize, byte: u8 },
    Branch,
    Local,
    OperandStack,
    FrameLimit,
    SlotLimit,
    HeapLimit,
    TypeMismatch,
    NullPointer,
    NegativeArraySize,
    ArrayBounds,
    UnsupportedArray,
    StepLimit,
    DivisionByZero,
    Return,
}
/// VM operation result.
pub type Result<T> = core::result::Result<T, Error>;
