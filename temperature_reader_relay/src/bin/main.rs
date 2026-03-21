#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]
#![reexport_test_harness_main = "test_main"]
#![feature(custom_test_frameworks)]
#![test_runner(test_runner)]

use defmt::{error, info};
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::{DriveMode, Flex, Level, OutputConfig};
use esp_hal::main;
use esp_hal::rmt::Rmt;
use esp_hal::time::{Duration, Instant, Rate};
use esp_hal_smartled::{SmartLedsAdapter, smart_led_buffer};
use onewire::{DS18B20, DeviceSearch, OneWire};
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
    led.write(brightness([BLUE].into_iter(), 5)).unwrap();
    let mut relay_state: bool = false;

    let mut delay = Delay::new();
    let mut sens_pin = Flex::new(peripherals.GPIO4);
    let output_config = OutputConfig::default().with_drive_mode(DriveMode::OpenDrain);
    sens_pin.apply_output_config(&output_config);

    // Enable both directions simultaneously
    sens_pin.set_input_enable(true);
    sens_pin.set_output_enable(true);

    // Start with the line "released" (High via pull-up)
    sens_pin.set_level(Level::High);

    // let mut adapter_pin = OneWirePinAdapter(sens_pin);
    let mut wire = OneWire::new(sens_pin, false);

    let mut first_iteration = true;
    'infinite: loop {
        if !first_iteration {
            wait(1000); // Prevent spam
        } else {
            first_iteration = false;
        }

        if wire
            .reset(&mut delay)
            .inspect_err(|err| error!("Failed to reset wire: {}", defmt::Debug2Format(err)))
            .is_err()
        {
            continue 'infinite;
        }

        // Start searching for a sensor (we just care to get the first one)
        let mut search = DeviceSearch::new();
        let Ok(device) = wire
            .search_next(&mut search, &mut delay)
            .inspect_err(|err| {
                error!(
                    "Failed to search for temperature sensor: {}",
                    defmt::Debug2Format(err)
                )
            })
        else {
            continue;
        };
        let Some(device) = device else {
            info!("No temperature sensor found");
            continue;
        };

        info!(
            "Found temperature sensor: {:?}",
            defmt::Debug2Format(&device)
        );

        // Construct the sensor driver
        let Ok(sensor) = DS18B20::new(device).inspect_err(|err| {
            error!(
                "Failed to create temperature sensor: {}",
                defmt::Debug2Format(err)
            )
        }) else {
            continue;
        };

        'measure: loop {
            // Start a measurement
            let Ok(resolution) = sensor
                .measure_temperature(&mut wire, &mut delay)
                .inspect_err(|err| {
                    error!(
                        "Failed to start temperature measurement: {}",
                        defmt::Debug2Format(err)
                    )
                })
            else {
                continue 'measure;
            };

            // After starting a measurement, we need to wait for the measurement to finish
            // The time we need to wait, depends on the resolution (more resolution takes longer)
            wait(resolution.time_ms() as u64);

            // Retrieve the measured temperature from the sensor
            let Ok(raw_temperature) =
                sensor
                    .read_temperature(&mut wire, &mut delay)
                    .inspect_err(|err| {
                        error!("Failed to read temperature: {}", defmt::Debug2Format(err))
                    })
            else {
                continue 'measure;
            };

            // Process and log the temperature
            let (integer, fraction) = onewire::ds18b20::split_temp(raw_temperature);
            let temperature = (integer as f32) + (fraction as f32) / 10000.0;

            info!(
                "Current temperature: {}, relay state: {}",
                temperature, relay_state
            );
            if temperature > 20.0 && relay_state == true {
                info!("Turn off relay");
                relay_state = false;
                led.write(brightness([BLUE].into_iter(), 5)).unwrap();
            } else if temperature < 15.0 && relay_state == false {
                info!("Turn on relay");
                relay_state = true;
                led.write(brightness([RED].into_iter(), 5)).unwrap();
            }
        }
    }
}

fn wait(millis: u64) {
    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(millis) {}
}

fn test_runner(_test: &[&i32]) {
    loop {}
}
