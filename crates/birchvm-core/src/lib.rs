#![no_std]
#![forbid(unsafe_code)]
//! Allocation-free interpreter for the BirchVM Java 8 object profile.

mod class;
mod decode;
mod engine;
mod fault;
mod heap;
pub mod image;
mod runtime;
pub use class::Class;
pub use engine::{TraceFrame, Vm};
pub use heap::HeapStatistics;

/// Controlled class loading and execution failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Format,
    ImageFormat,
    Platform,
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
    IllegalArgument,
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
