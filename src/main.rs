#![no_main]
#![no_std]

use core::cell::RefCell;
use fugit::{Duration, Instant};
use fugit::{HertzU32};
use timers::Ticker;
use heapless::String;
use core::fmt::Write; // needed for write!

use panic_halt as _;
mod timers;
use crate::timers::MyTimer;
use fugit::ExtU64;

mod myrng;
use crate::myrng::{MyRng, RngCore};

use stm32f7xx_hal::{
    
    gpio::{ GpioExt  },
    pac,
    rcc::{  HSEClock, HSEClockMode, RccExt, PLLP },
    rtc::{  Rtc, RtcClock },
    serial::{ Config, Serial },
};
use cortex_m_rt::entry;
use cortex_m_semihosting::{ hprintln };

#[entry]
fn main() -> ! {
    let mut temp:i32=0;
    while  temp<1000_000  {
        temp +=1;
    }

    let mut dp = pac::Peripherals::take().unwrap();

    let gpioa = dp.GPIOA.split(); // DAC
    let gpiob = dp.GPIOB.split(); //LED digital out
    let gpioc = dp.GPIOC.split(); // Button Digital in
    let gpiod = dp.GPIOD.split(); // UART2
    // Initialize the system clock
    let mut my_rng= MyRng::new(dp.RNG, &mut dp.RCC);
    let mut rcc = dp.RCC.constrain();
    // Configure the clock based on STM32IDECubeMX

    let clocks = rcc.cfgr
        // .lse(lse_var)   lse in HAL is not implemented
        .hse(HSEClock::new(HertzU32::MHz(8), HSEClockMode::Oscillator)) //8 MHz HSE crystal
        .sysclk(HertzU32::MHz(216)) // Set system clock to 216 MHz
        .use_pll()
        .pclk1(HertzU32::MHz(54))
        .pllq(9) // Set PLLQ
        .plln(216)
        .pllp(PLLP::Div2)
        .pllm(4)
        .freeze();
    let mut led1 = gpiob.pb0.into_push_pull_output();
    let mut led2 = gpiob.pb7.into_push_pull_output();
    let mut led3 = gpiob.pb14.into_push_pull_output();

    // Create a new RTC instance   - See  AN4759 Table 7.
    // HSE = 8Mhz_crystal/8 = 1Mhz
    let mut my_rtc = Rtc::new(
        dp.RTC,
        7999,
        127,
        RtcClock::Hse { divider: 8 },
        clocks,
        &mut rcc.apb1,  //rcc.apb1,
        &mut dp.PWR
    ).expect("RTC initialization failed");
    
    let mut ticker = Ticker::new(my_rtc);
    let mut my_timer: RefCell<MyTimer> = RefCell::new(MyTimer::new(100.millis(), & mut ticker));
    let mut serial_config = Config::default();
    serial_config.baud_rate = HertzU32::Hz(115200);
    // Configure UART2 on PD5 (TX) and PD6 (RX)

    let tx = gpiod.pd5.into_alternate(); // Set PA9 to alternate function for TX
    let rx = gpiod.pd6.into_alternate(); // Set PA10 to alternate function for RX
    let serial = Serial::new(dp.USART2, (tx, rx), &clocks, serial_config);
    let (mut txU, mut rxU) = serial.split();

    let mut mm = my_timer.borrow_mut();
    loop {
        led1.set_low();
        txU.write_str("1\r\n");
        mm.blocking_is_ready();
        match my_rng.random_u32() {
            Ok(val) => {
                let mut buf: String<16> = String::new();
                write!(buf, "{}", val).unwrap(); // write formatted number
                txU.write_str(buf.as_mut_str());
            }
            Err(val) => {
                txU.write_str ("Failed to generate RNG\n\r");
                let _ = match val{
                    myrng::RngError::SeedError => txU.write_str("Seed ERROR\n\r"),
                    myrng::RngError::ClockError =>  txU.write_str("Clock Error\n\r"),
                };
            }        
        }
        led1.set_high();
        mm.blocking_is_ready();
    }
}

/* Needed to be able to compile for this processor */
use critical_section::{ self, acquire };

#[unsafe(no_mangle)]
pub unsafe extern "C" fn _critical_section_1_0_acquire() {
    acquire();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn _critical_section_1_0_release() {
    // No action needed; just return.
}

use crate::pac::interrupt;
#[interrupt]
fn QUADSPI() {
    // dummy QUADSPI interrupt handler or you get link error, must be a BUG!!!
}
