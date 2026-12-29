#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

extern crate alloc;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::timer::timg::TimerGroup;
use log::info;
use crash_report::ReportConfig;
use esp_hal::flash::{Config as FlashConfig, Flash};

esp_bootloader_esp_idf::esp_app_desc!();

/// partitions.csv の crashlog の先頭
const CRASHLOG_OFFSET: u32 = 0x40_0000;

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // 内部RAMのヒープ(Wi-Fi用)とPSRAMのヒープ
    esp_alloc::heap_allocator!(size: 72 * 1024);

    // R8モジュールのPSRAMはOctal接続。
    // 2引数版はデフォルト設定になるため、Octalを明示する3引数版を使う。
    // PSRAM初期化は割り込み/RTOSの開始より前に行う。
    esp_alloc::psram_allocator!(
        peripherals.PSRAM,
        esp_hal::psram,
        esp_hal::psram::PsramConfig {
            mode: esp_hal::psram::PsramMode::OctalSpi,
            ..Default::default()
        }
    );

    // ネイティブUSB(USB JTAG/serial側のポート)にログを出す
    esp_log::init_usb!(peripherals);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    let debug_switch = Input::new(
        peripherals.GPIO4,
        InputConfig::default().with_pull(Pull::Up),
    );
    // プルアップが安定するまで少し待つ
    Timer::after(Duration::from_millis(1)).await;

    let debug_enabled = debug_switch.is_low();
    if debug_enabled {
        info!("debug mode enabled");
    }

    // パニック直後か、デバッグスイッチONで未送信があれば、通知だけして待機する
    let mut flash = Flash::new(peripherals.FLASH, FlashConfig::default()).unwrap();
    // SAFETY: CRASHLOG_OFFSET は partitions.csv で確保した専用領域
    let pending = unsafe { crash_report::recover(&mut flash, CRASHLOG_OFFSET) };
    if let Some(pending) = pending.filter(|p| p.fresh || debug_enabled) {
        let report = ReportConfig {
            ssid: env!("SSID"),
            password: env!("PASSWORD"),
            pc_ip: env!("PC_IP").parse().unwrap(),
        };
        if crash_report::send(spawner, peripherals.WIFI, &report, &pending.message).await {
            // SAFETY: recover と同じ領域
            unsafe { crash_report::mark_sent(&mut flash, CRASHLOG_OFFSET) };
        }
        loop {
            Timer::after(Duration::from_secs(1)).await;
        }
    }

    let _ = spawner;

    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}
