//! パニック中の処理。RTC RAMにだけ書く
use core::{fmt::Write, panic::PanicInfo, ptr};

use crate::{LEN, Message};

const MAGIC: u32 = 0xC0DE_DEAD;

#[esp_hal::ram(unstable(rtc_fast, persistent))]
static mut SAVED_MAGIC: u32 = 0;
#[esp_hal::ram(unstable(rtc_fast, persistent))]
static mut SAVED_LEN: u32 = 0;
#[esp_hal::ram(unstable(rtc_fast, persistent))]
static mut SAVED_MSG: [u8; LEN] = [0; LEN];

pub(crate) fn load() -> Option<Message> {
    // SAFETY: 起動直後に読むだけ
    unsafe {
        if ptr::read_volatile(&raw const SAVED_MAGIC) != MAGIC {
            return None;
        }
        let len = (ptr::read_volatile(&raw const SAVED_LEN) as usize).min(LEN);
        let bytes = ptr::read_volatile(&raw const SAVED_MSG);
        let vec = heapless::Vec::from_slice(&bytes[..len]).ok()?;
        Message::from_utf8(vec).ok()
    }
}

pub(crate) fn clear() {
    // SAFETY: 単一のコアから書く
    unsafe { ptr::write_volatile(&raw mut SAVED_MAGIC, 0) }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut msg = Message::new();
    let _ = write!(msg, "{info}");

    // SAFETY: この後は再起動するだけ。MAGICは最後に書く
    unsafe {
        let mut buf = [0u8; LEN];
        buf[..msg.len()].copy_from_slice(msg.as_bytes());
        ptr::write_volatile(&raw mut SAVED_MSG, buf);
        ptr::write_volatile(&raw mut SAVED_LEN, msg.len() as u32);
        ptr::write_volatile(&raw mut SAVED_MAGIC, MAGIC);
    }
    esp_hal::system::software_reset()
}
