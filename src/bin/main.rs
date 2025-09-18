#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use defmt::*;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::interconnect::{InputSignal, OutputSignal, PeripheralOutput};
use esp_hal::gpio::{Output, OutputConfig};
use esp_hal::main;
use esp_hal::time::Instant;
use esp_hal::uart;
use sbus_rs::{StreamingParser, SBUS_FOOTER};

use core::unreachable;
extern crate alloc;
const NUMBER_OF_SLOT: usize = 32;
const SLOT_ID: [u8; NUMBER_OF_SLOT] = [
    0x03, 0x83, 0x43, 0xC3, 0x23, 0xA3, 0x63, 0xE3, 0x13, 0x93, 0x53, 0xD3, 0x33, 0xB3, 0x73, 0xF3,
    0x0B, 0x8B, 0x4B, 0xCB, 0x2B, 0xAB, 0x6B, 0xEB, 0x1B, 0x9B, 0x5B, 0xDB, 0x3B, 0xBB, 0x7B, 0xFB,
];

fn sbus2_slot_from_footer(footer: u8) -> Option<u8> {
    if footer == SBUS_FOOTER {
        return None;
    }
    Some(((footer & 0x30) >> 4) * 8)
}
#[main]
fn main() -> ! {
    let esp32s3_config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());

    let delay = Delay::new();
    let peripherals = esp_hal::init(esp32s3_config);
    esp_alloc::heap_allocator!(size: 64 * 1024);

    let sbus_rx = peripherals.GPIO1; //ESP32-S3-Zero
    let sbus_tx = peripherals.GPIO2;

    let sbus_tx = Output::new(
        sbus_tx,
        esp_hal::gpio::Level::High,
        OutputConfig::default().with_pull(esp_hal::gpio::Pull::None),
    );
    let sbus_tx = OutputSignal::from(sbus_tx).with_output_inverter(true);
    sbus_tx.connect_peripheral_to_output(esp_hal::gpio::OutputSignal::U1TXD);
    let sbus_uart_config = uart::Config::default()
        .with_parity(uart::Parity::Even)
        .with_stop_bits(uart::StopBits::_2)
        .with_data_bits(uart::DataBits::_8)
        .with_baudrate(100_000);

    let sbus_uart = esp_hal::uart::Uart::new(peripherals.UART1, sbus_uart_config)
        .unwrap()
        .with_rx(InputSignal::from(sbus_rx).with_input_inverter(true));
    let mut sbus_stream = StreamingParser::new();
    let mut buf = [0u8; 1];
    let (mut rx, mut tx) = sbus_uart.split();
    info!("ready");
    loop {
        match rx.read(&mut buf) {
            Ok(count) if count > 0 => {
                let byte = buf[0];
                match sbus_stream.push_byte(byte) {
                    Ok(Some(_p)) => {
                        if let Some(slot) = sbus2_slot_from_footer(byte) {
                            delay.delay_millis(2);
                            for i in 0..8 {
                                let slot = slot + i;
                                let start = Instant::now();
                                if slot == 8 {
                                    tx.write(&[SLOT_ID[slot as usize], 0x7E, 0x80]).unwrap();
                                }
                                delay.delay_micros(660 - start.elapsed().as_micros() as u32);
                            }
                        }
                    }
                    Err(e) => error!("{}", e),
                    Ok(None) => {}
                }
            }
            Ok(_) => {
                unreachable!()
            }
            Err(e) => error!("UART read error: {:?}", e),
        }
    }
}
