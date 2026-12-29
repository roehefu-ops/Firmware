//! フラッシュへの保存。最新の1件を1セクタに置く
//! 配置(ワード単位): [0]=MAGIC [1]=長さ [2]=未送信は0xFFFF_FFFF [3..]=本文
use esp_hal::flash::Flash;

use crate::{LEN, Message, panic};

const MAGIC: u32 = 0x4352_4C47;
const UNSENT: u32 = u32::MAX;
const WORDS: usize = 3 + LEN / 4;

pub struct Pending {
    pub message: Message,
    /// 直前の起動でパニックした
    pub fresh: bool,
}

/// 起動時に呼ぶ。RTC RAMの内容をフラッシュに移し、未送信の記録を返す。
///
/// # Safety
/// `offset` はこの記録専用の4096バイト境界の領域であること。
pub unsafe fn recover(flash: &mut Flash<'_>, offset: u32) -> Option<Pending> {
    if let Some(message) = panic::load() {
        // SAFETY: 呼び出し元が専用領域であることを保証する
        if unsafe { save(flash, offset, &message) } {
            panic::clear();
        }
        return Some(Pending { message, fresh: true });
    }
    let message = load(flash, offset)?;
    Some(Pending { message, fresh: false })
}

unsafe fn save(flash: &mut Flash<'_>, offset: u32, message: &str) -> bool {
    let mut words = [0u32; WORDS];
    words[0] = MAGIC;
    words[1] = message.len() as u32;
    words[2] = UNSENT;
    for (i, chunk) in message.as_bytes().chunks(4).enumerate() {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        words[3 + i] = u32::from_le_bytes(word);
    }
    // SAFETY: 専用領域。MAGICを最後に書き、書きかけを読まないようにする
    unsafe {
        flash.erase(offset, offset + Flash::SECTOR_SIZE).is_ok()
            && flash.write(offset + 4, &words[1..]).is_ok()
            && flash.write(offset, &words[..1]).is_ok()
    }
}

fn load(flash: &mut Flash<'_>, offset: u32) -> Option<Message> {
    let mut words = [0u32; WORDS];
    flash.read(offset, &mut words).ok()?;
    if words[0] != MAGIC || words[2] != UNSENT {
        return None;
    }
    let len = (words[1] as usize).min(LEN);
    let mut bytes = heapless::Vec::<u8, LEN>::new();
    for byte in words[3..].iter().flat_map(|w| w.to_le_bytes()).take(len) {
        bytes.push(byte).ok()?;
    }
    Message::from_utf8(bytes).ok()
}

/// 送信済みの印を付ける(1を0にするだけなので消去は不要)
///
/// # Safety
/// `recover` と同じ領域を渡すこと。
pub unsafe fn mark_sent(flash: &mut Flash<'_>, offset: u32) {
    panic::clear();
    // SAFETY: 呼び出し元が専用領域であることを保証する
    let _ = unsafe { flash.write(offset + 8, &[0]) };
}
