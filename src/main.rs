#![no_std]
#![no_main]

use cyw43_pio::{DEFAULT_CLOCK_DIVIDER, PioSpi};
use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::{DMA_CH0, PIO0};
use embassy_rp::pio::{InterruptHandler, Pio};
use embassy_time::{Duration, Timer};
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

// Bind the PIO0 interrupt to Embassy's handler
bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => InterruptHandler<PIO0>;
});

// The CYW43 driver needs its own background task to handle firmware events
#[embassy_executor::task]
async fn cyw43_task(
    runner: cyw43::Runner<'static, Output<'static>, PioSpi<'static, PIO0, 0, DMA_CH0>>,
) -> ! {
    runner.run().await
}

async fn init<'a>(spawner: Spawner) -> cyw43::Control<'a> {
    // Grab all RP2040 peripherals
    let p = embassy_rp::init(Default::default());

    // Load the CYW43 firmware blobs (bundled at compile time)
    let fw = include_bytes!("../cyw43-firmware/43439A0.bin");
    let clm = include_bytes!("../cyw43-firmware/43439A0_clm.bin");
    // let nvram = include_bytes!("../cyw43-firmware/nvram_rp2040.bin");

    // CYW43 is connected to the RP2040 via PIO-based SPI
    let pwr = Output::new(p.PIN_23, Level::Low);
    let cs = Output::new(p.PIN_25, Level::High);

    let mut pio = Pio::new(p.PIO0, Irqs);
    let spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        DEFAULT_CLOCK_DIVIDER,
        pio.irq0,
        cs,
        p.PIN_24,
        p.PIN_29,
        p.DMA_CH0,
    );

    // Initialise the CYW43 driver (wifi_net not used here, just the control half)
    static STATE: StaticCell<cyw43::State> = StaticCell::new();
    let state = STATE.init(cyw43::State::new());

    let (_net_device, mut control, runner) = cyw43::new(state, pwr, spi, fw).await;

    // Spawn the background task that keeps the CYW43 firmware ticking
    spawner.spawn(cyw43_task(runner)).unwrap();

    // Load the CLM (Country/regulatory) blob
    control.init(clm).await;

    // Set the chip into low-power station mode (no wifi needed for blink)
    control
        .set_power_management(cyw43::PowerManagementMode::PowerSave)
        .await;

    control
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut control = init(spawner).await;
    info!("Blinking Pico W LED!");

    loop {
        info!("LED on");
        control.gpio_set(0, true).await; // GPIO 0 on the CYW43 = onboard LED
        Timer::after(Duration::from_millis(500)).await;

        info!("LED off");
        control.gpio_set(0, false).await;
        Timer::after(Duration::from_millis(500)).await;
    }
}
