use birchvm_core::{Error, Result, image::Platform};

#[derive(Default)]
pub struct Desktop {
    pub elapsed_ms: u64,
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
    fn uart(&mut self, value: i32) -> Result<()> {
        let byte = u8::try_from(value).map_err(|_| Error::Platform)?;
        println!("{} ms UART={byte}", self.elapsed_ms);
        Ok(())
    }
}
