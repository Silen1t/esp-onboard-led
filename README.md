# esp-onboard-led

Async driver for the built-in RGB (WS2812) LED on ESP32 dev boards, using esp-hal's RMT.

## Support

- **Tested:** ESP32-S3 (`esp32s3` feature).
- **Untested, might work:** ESP32, ESP32-S2, ESP32-C3, ESP32-C6. Reports welcome.
- **Not supported:** chips without RMT (e.g. ESP32-C2) and boards whose onboard LED is a plain single-color LED.

Supports esp-hal `1.x`. Select exactly one chip feature.

## Usage

```toml
esp-onboard-led = { version = "0.1", features = ["esp32s3"] }
```

```rust,ignore
use esp_onboard_led::{OnboardLed, Color};

// GPIO48 on ESP32-S3-DevKitC-1 v1.0, GPIO38 on v1.1. Check your board.
let mut led = OnboardLed::new_s3(peripherals.RMT, peripherals.GPIO48)?;
led.write(Color { r: 0, g: 255, b: 0 }).await;
```

## Onboard LED pin by board

| Board | Pin |
| --- | --- |
| ESP32-S3-DevKitC-1 v1.0 | GPIO48 |
| ESP32-S3-DevKitC-1 v1.1 | GPIO38 |

Other boards differ, so check your schematic.
## Installation

Add this to your `Cargo.toml` (replace `esp32s3` with your chip):

```toml
esp-onboard-led = { git = "https://github.com/Silen1t/esp-onboard-led", features = ["esp32s3"] }
```

## License

MIT OR Apache-2.0
