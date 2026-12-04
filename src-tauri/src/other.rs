//! Desteklenmeyen platformlar için boş arka uç (yalnızca derlemeyi sürdürmek için).
use crate::battery::Device;
pub fn read_devices() -> Vec<Device> { vec![] }
pub fn set_login_item(_: bool) {}
pub fn attach_console() {}
pub fn taskbar_is_light() -> bool { false }
