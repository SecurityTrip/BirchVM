//! Extended hardware imports. The opcodes are stable across app updates.
use crate::{Error::ExternalCall, Result};

pub(super) const BASE: usize = 0x3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceOp {
    Input,
    Frequency,
    Analog,
    Available,
    Receive,
    ReadI2c,
    WriteRegister,
    BeginSpi,
    Exchange,
    EndSpi,
    Setting,
    Save,
    Remove,
}
use DeviceOp::*;

const OPS: &[(DeviceOp, &[u8], &[u8])] = &[
    (Input, b"input", b"(II)I"),
    (Frequency, b"frequency", b"(I)V"),
    (Analog, b"analog", b"()I"),
    (Available, b"available", b"()I"),
    (Receive, b"receive", b"()I"),
    (ReadI2c, b"readI2c", b"(II)I"),
    (WriteRegister, b"writeRegister", b"(III)V"),
    (BeginSpi, b"beginSpi", b"(II)V"),
    (Exchange, b"exchange", b"(I)I"),
    (EndSpi, b"endSpi", b"()V"),
    (Setting, b"setting", b"(II)I"),
    (Save, b"save", b"(II)V"),
    (Remove, b"remove", b"(I)V"),
];

pub(super) fn resolve(name: &[u8], desc: &[u8]) -> Result<usize> {
    OPS.iter()
        .position(|&(_, n, d)| n == name && d == desc)
        .map(|i| BASE + i)
        .ok_or(ExternalCall)
}

pub(super) fn decode(id: usize) -> Result<(DeviceOp, u8, u8)> {
    let &(op, _, desc) = OPS.get(id - BASE).ok_or(ExternalCall)?;
    Ok((op, (desc.len() - 3) as u8, u8::from(desc.ends_with(b"I"))))
}
