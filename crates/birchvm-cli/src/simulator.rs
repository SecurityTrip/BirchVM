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
        if !(0..=1000).contains(&ms) || self.elapsed_ms + ms as u64 > 10000 {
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
    fn wifi(&mut self) -> Result<()> {
        self.connected = true;
        println!("{} ms WiFi simulated", self.elapsed_ms);
        Ok(())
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
