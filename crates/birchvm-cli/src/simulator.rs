use birchvm_core::{Error, Result, image::Platform};

#[derive(Default)]
pub struct Desktop {
    pub elapsed_ms: u64,
    connected: bool,
}

impl Platform for Desktop {
    fn write(&mut self, pin: i32, level: i32) -> Result<()> {
        if pin != 2 || !(0..=1).contains(&level) {
            return Err(Error::Platform);
        }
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
        if pin != 2 || u8::try_from(duty).is_err() {
            return Err(Error::Platform);
        }
        println!("{} ms PWM{pin}={duty}", self.elapsed_ms);
        Ok(())
    }
    fn i2c(&mut self, address: i32, byte: i32) -> Result<()> {
        if !(8..=119).contains(&address) || u8::try_from(byte).is_err() {
            return Err(Error::Platform);
        }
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
