use super::*;
pub struct Panel {
    pub h: HWND,
}
impl Panel {
    pub unsafe fn open() -> Self {
        Self {
            h: window("Settings"),
        }
    }
    pub fn draw(&mut self, _: &Config, _: Mode, _: u64, _: bool) {}
    pub fn handle(&mut self, _: &MSG, _: &mut Config) -> bool {
        false
    }
}
