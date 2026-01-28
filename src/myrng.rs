

use stm32f7xx_hal::pac::{self, RNG};

#[derive(Debug)]
pub enum RngError {
    SeedError,
    ClockError,
}

pub struct MyRng  {
    rng: stm32f7xx_hal::pac::RNG,
    healthy: bool,
}
pub trait RngCore {
    /// Return a random u32, or an error
    fn random_u32(&mut self) -> Result<u32, RngError>;

    /// Fill a buffer with random bytes
    fn fill_bytes(&mut self, buf: &mut [u8]) -> Result<(), RngError>;
}

impl MyRng {
    pub fn new(rng: pac::RNG, rcc: &mut pac::RCC) -> Self {
        // Enable RNG clock in RCC
        rcc.ahb2enr.modify(|_, w| w.rngen().set_bit());

        // Enable RNG peripheral
        rng.cr.modify(|_, w| w.rngen().set_bit());
        Self {
            rng,
            healthy: true,
        }
    }
}

impl RngCore for MyRng {
    fn random_u32(&mut self) -> Result<u32, RngError> {
        let sr = self.rng.sr.read();

        if sr.seis().bit_is_set() {
            self.rng.sr.modify(|_, w| w.seis().clear_bit());
            return Err(RngError::SeedError);
        }

        if sr.ceis().bit_is_set() {
            self.rng.sr.modify(|_, w| w.ceis().clear_bit());
            return Err(RngError::ClockError);
        }

        if sr.drdy().bit_is_set() {
            Ok(self.rng.dr.read().bits())
        } else {
            Err(RngError::ClockError)
        }
    }

    fn fill_bytes(&mut self, buf: &mut [u8]) -> Result<(), RngError> {
        for chunk in buf.chunks_mut(4) {
            let val = self.random_u32()?;
            chunk.copy_from_slice(&val.to_le_bytes()[..chunk.len()]);
        }
        Ok(())
    }
}
