#![no_std]
#![doc = include_str!("../README.md")]

use esp_hal::gpio::interconnect::PeripheralOutput;
use esp_hal::peripherals::RMT;
use esp_hal::rmt::Rmt;
use esp_hal::time::Rate;
use esp_hal_smartled::{buffer_size, color_order, RmtSmartLeds, WS2812_TIMING};
use smart_leds::{brightness, SmartLedsWriteAsync, RGB8};

pub use smart_leds::RGB8 as Color;

const LED_BUF: usize = buffer_size::<RGB8>(1);

/// Default brightness used by [`OnboardLed::write`].
pub const DEFAULT_INTENSITY: u8 = 40;

/// Error returned when the RMT peripheral or LED driver fails to initialize.
#[derive(Debug)]
pub struct InitError;

/// The built-in WS2812-style RGB LED, driven asynchronously over RMT.
pub struct OnboardLed<'d> {
    led: RmtSmartLeds<'d, LED_BUF, esp_hal::Async, RGB8, color_order::Grb>,
}

impl<'d> OnboardLed<'d> {
    /// Generic constructor: you choose the pin and the RMT clock rate.
    pub fn new(
        rmt: RMT<'d>,
        pin: impl PeripheralOutput<'d>,
        rate: Rate,
    ) -> Result<Self, InitError> {
        let rmt = Rmt::new(rmt, rate).map_err(|_| InitError)?.into_async();
        let led = RmtSmartLeds::new(WS2812_TIMING, rmt.channel0, pin, rate)
            .map_err(|_| InitError)?;
        Ok(Self { led })
    }

    /// Set the color at [`DEFAULT_INTENSITY`].
    pub async fn write(&mut self, color: RGB8) {
        self.write_with_intensity(color, DEFAULT_INTENSITY).await;
    }

    /// Set the color with a custom intensity (0-255).
    pub async fn write_with_intensity(&mut self, color: RGB8, intensity: u8) {
        // A failed LED write is not worth crashing for.
        let _ = self.led.write(brightness([color].into_iter(), intensity)).await;
    }

    /// Turn the LED off.
    pub async fn off(&mut self) {
        self.write_with_intensity(RGB8::default(), 0).await;
    }
}

#[cfg(feature = "esp32s3")]
impl<'d> OnboardLed<'d> {
    /// ESP32-S3 shortcut: uses the 80 MHz RMT clock. You still pass the pin,
    /// because it varies by board (GPIO48 on DevKitC-1 v1.0, GPIO38 on v1.1).
    pub fn new_s3(rmt: RMT<'d>, pin: impl PeripheralOutput<'d>) -> Result<Self, InitError> {
        Self::new(rmt, pin, Rate::from_mhz(80))
    }
}