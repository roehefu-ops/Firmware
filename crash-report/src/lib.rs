//! パニックを保存して、再起動後にWi-Fiで通知する。
#![no_std]

mod panic;
mod report;
mod store;

pub use report::{ReportConfig, send};
pub use store::{Pending, mark_sent, recover};

/// 保存するメッセージの最大バイト数
pub const LEN: usize = 256;
pub type Message = heapless::String<LEN>;
