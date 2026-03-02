#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use defmt::info;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::rmt::Rmt;
use esp_hal::time::{Duration, Instant, Rate};
use esp_hal_smartled::{SmartLedsAdapter, smart_led_buffer};
use panic_rtt_target as _;
use smart_leds::colors::{BLUE, GREEN, RED};
use smart_leds::{SmartLedsWrite, brightness};

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    rtt_target::rtt_init_defmt!();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let mut led_buffer = smart_led_buffer!(1);
    let mut led = {
        let rmt = Rmt::new(peripherals.RMT, Rate::from_mhz(80)).expect("Failed to initialize RMT0");
        SmartLedsAdapter::new(rmt.channel0, peripherals.GPIO48, &mut led_buffer)
    };

    let mut color = RED;
    loop {
        info!("Hello world!");
        led.write(brightness([color].into_iter(), 10)).unwrap();
        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(500) {}
        if color == RED {
            color = BLUE;
        } else if color == BLUE {
            color = GREEN;
        } else if color == GREEN {
            color = RED;
        }
    }
}
