use birchvm_core::{
    Error, Result,
    image::{DeviceOp, Platform},
};
use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
pub struct Desktop {
    pub elapsed_ms: u64,
    connected: bool,
    pins: [Option<i32>; 17],
    settings: [Option<i32>; 16],
    registers: BTreeMap<(i32, i32), i32>,
    rx: VecDeque<u8>,
    spi: bool,
}

fn gpio(pin: i32) -> bool {
    matches!(pin, 2 | 12..=14 | 16)
}

impl Platform for Desktop {
    fn device(&mut self, op: DeviceOp, args: &[i32]) -> Result<i32> {
        use DeviceOp::*;
        let value = match (op, args) {
            (Input, &[pin, pull @ 0..=1])
                if gpio(pin) && !(pull == 1 && pin == 16) && !self.spi =>
            {
                self.pins[pin as usize].unwrap_or(pull)
            }
            (Frequency, &[100..=40000]) => 0,
            (Analog, []) => 512,
            (Available, []) => self.rx.len() as i32,
            (Receive, []) => self.rx.pop_front().map_or(-1, i32::from),
            (ReadI2c, &[address @ 8..=119, reg @ -1..=255]) => {
                *self.registers.get(&(address, reg)).unwrap_or(&255)
            }
            (WriteRegister, &[address @ 8..=119, reg @ 0..=255, byte @ 0..=255]) => {
                self.registers.insert((address, reg), byte);
                0
            }
            (BeginSpi, &[10000..=8000000, 0..=3]) if !self.spi => {
                self.spi = true;
                0
            }
            (Exchange, &[byte @ 0..=255]) if self.spi => byte,
            (EndSpi, []) if self.spi => {
                self.spi = false;
                0
            }
            (Setting, &[slot @ 0..=15, fallback]) => {
                self.settings[slot as usize].unwrap_or(fallback)
            }
            (Save, &[slot @ 0..=15, n]) => {
                self.settings[slot as usize] = Some(n);
                0
            }
            (Remove, &[slot @ 0..=15]) => {
                self.settings[slot as usize] = None;
                0
            }
            _ => return Err(Error::Platform),
        };
        println!("{} ms simulated {op:?}{args:?} = {value}", self.elapsed_ms);
        Ok(value)
    }

    fn write(&mut self, pin: i32, level: i32) -> Result<()> {
        if !gpio(pin) || self.spi || !(0..=1).contains(&level) {
            return Err(Error::Platform);
        }
        self.pins[pin as usize] = Some(level);
        println!("{} ms GPIO{pin}={level}", self.elapsed_ms);
        Ok(())
    }
    fn sleep(&mut self, ms: i32) -> Result<()> {
        let remaining = 10_000 - self.elapsed_ms;
        if ms < 0 || ms as u64 > remaining {
            eprintln!(
                "Time.sleep({ms}) is outside 0..={remaining} ms. Each cycle allows 10000 ms of sleep."
            );
            return Err(Error::Platform);
        }
        self.elapsed_ms += ms as u64;
        Ok(())
    }
    fn pwm(&mut self, pin: i32, duty: i32) -> Result<()> {
        if !gpio(pin) || self.spi || u8::try_from(duty).is_err() {
            return Err(Error::Platform);
        }
        println!("{} ms PWM{pin}={duty}", self.elapsed_ms);
        Ok(())
    }
    fn i2c(&mut self, address: i32, byte: i32) -> Result<()> {
        if !(8..=119).contains(&address) || u8::try_from(byte).is_err() {
            return Err(Error::Platform);
        }
        self.registers.insert((address, -1), byte);
        println!("{} ms I2C[{address}]={byte}", self.elapsed_ms);
        Ok(())
    }
    fn scan(&mut self) -> Result<()> {
        println!(
            "{} ms I2C scan simulated (no physical bus)",
            self.elapsed_ms
        );
        Ok(())
    }
    fn wifi(&mut self) -> Result<()> {
        self.connected = true;
        println!("{} ms WiFi simulated", self.elapsed_ms);
        Ok(())
    }
    fn join(&mut self) -> Result<bool> {
        self.connected = true;
        println!("{} ms WiFi simulated 192.0.2.123", self.elapsed_ms);
        Ok(true)
    }
    fn ip_octet(&mut self, index: i32) -> Result<u8> {
        if !self.connected {
            return Err(Error::Platform);
        }
        [192, 0, 2, 123]
            .get(index as usize)
            .copied()
            .ok_or(Error::Platform)
    }
    fn panel(&mut self, index: i32) -> Result<u8> {
        match index {
            -1 | -2 => Ok(0),
            0..=31 if self.connected => Ok(b"PIN 000000      192.0.2.123     "[index as usize]),
            _ => Err(Error::Platform),
        }
    }
    fn udp(&mut self, byte: i32) -> Result<()> {
        if !self.connected || u8::try_from(byte).is_err() {
            return Err(Error::Platform);
        }
        println!("{} ms UDP={byte}", self.elapsed_ms);
        Ok(())
    }
    fn uart(&mut self, value: i32) -> Result<()> {
        let byte = u8::try_from(value).map_err(|_| Error::Platform)?;
        println!("{} ms UART={byte}", self.elapsed_ms);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DeviceOp::*;

    #[test]
    fn gpio_and_pwm_exclude_reserved_pins() {
        let mut b = Desktop::default();
        for pin in [2, 12, 13, 14, 16] {
            b.write(pin, 1).unwrap();
            assert_eq!(b.device(Input, &[pin, 0]), Ok(1));
            b.pwm(pin, 127).unwrap();
        }
        for pin in [-1, 0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15, 17] {
            assert!(b.write(pin, 1).is_err());
            assert!(b.device(Input, &[pin, 0]).is_err());
            assert!(b.pwm(pin, 0).is_err());
        }
        assert!(b.device(Input, &[16, 1]).is_err());
        for hz in [99, 40001] {
            assert!(b.device(Frequency, &[hz]).is_err());
        }
        assert_eq!(b.device(Analog, &[]), Ok(512));
    }

    #[test]
    fn bus_state_and_bytes() {
        let mut b = Desktop::default();
        b.rx.extend([0, 255]);
        assert_eq!(b.device(Available, &[]), Ok(2));
        for byte in [0, 255, -1] {
            assert_eq!(b.device(Receive, &[]), Ok(byte));
        }
        b.device(WriteRegister, &[72, 3, 42]).unwrap();
        assert_eq!(b.device(ReadI2c, &[72, 3]), Ok(42));
        assert_eq!(b.device(ReadI2c, &[73, 3]), Ok(255));
        assert!(b.device(ReadI2c, &[0, -1]).is_err());
        assert!(b.device(WriteRegister, &[72, 3, 256]).is_err());
        assert!(b.device(Exchange, &[1]).is_err());
        assert!(b.device(BeginSpi, &[1000000, 4]).is_err());
        b.device(BeginSpi, &[1000000, 3]).unwrap();
        assert!(b.device(BeginSpi, &[1000000, 0]).is_err());
        assert!(b.write(13, 1).is_err());
        assert_eq!(b.device(Exchange, &[255]), Ok(255));
        b.device(EndSpi, &[]).unwrap();
        assert!(b.device(EndSpi, &[]).is_err());
    }

    #[test]
    fn settings_preserve_full_range_and_fallback() {
        let mut b = Desktop::default();
        assert_eq!(b.device(Setting, &[15, -1]), Ok(-1));
        for value in [i32::MIN, 0, i32::MAX] {
            b.device(Save, &[15, value]).unwrap();
            assert_eq!(b.device(Setting, &[15, 42]), Ok(value));
        }
        b.device(Remove, &[15]).unwrap();
        assert_eq!(b.device(Setting, &[15, 7]), Ok(7));
        assert!(b.device(Save, &[16, 0]).is_err());
        assert!(b.device(Setting, &[-1, 0]).is_err());
    }

    #[test]
    fn sleep_uses_one_budget_per_cycle() {
        let mut board = Desktop::default();
        board.sleep(1000).unwrap();
        board.sleep(2000).unwrap();
        assert_eq!(board.elapsed_ms, 3000);
        assert_eq!(board.sleep(-1), Err(Error::Platform));
        assert_eq!(board.sleep(7001), Err(Error::Platform));
        board.sleep(7000).unwrap();
        board.sleep(0).unwrap();
        assert_eq!(board.sleep(1), Err(Error::Platform));
        assert_eq!(Desktop::default().sleep(10000), Ok(()));
    }
}
