//! Paleta e dimensões do explorador.

pub mod colors {
    pub const WINDOW_BG: u32 = 0xFF1E1E2E;
    pub const TOOLBAR_BG: u32 = 0xFF181825;
    pub const ADDRESS_BG: u32 = 0xFF11111B;
    pub const BUTTON_BG: u32 = 0xFF313244;
    pub const HEADER_BG: u32 = 0xFF242436;
    pub const STATUS_BG: u32 = 0xFF181825;
    pub const ROW_SELECTED: u32 = 0xFF34364A;
    pub const ROW_BORDER: u32 = 0xFF2B2D3D;
    pub const SCROLL_TRACK: u32 = 0xFF181825;
    pub const SCROLL_THUMB: u32 = 0xFF585B70;
    pub const TEXT: u32 = 0xFFCDD6F4;
    pub const TEXT_SECONDARY: u32 = 0xFFA6ADC8;
    pub const MUTED: u32 = 0xFF7F849C;
    pub const ACCENT: u32 = 0xFF89B4FA;
    pub const BORDER: u32 = 0xFF45475A;
    pub const FOLDER: u32 = 0xFFF9E2AF;
    pub const FILE: u32 = 0xFF89B4FA;
    pub const EXECUTABLE: u32 = 0xFFA6E3A1;
}

pub mod layout {
    pub const TOOLBAR_HEIGHT: u32 = 44;
    pub const LIST_HEADER_HEIGHT: u32 = 32;
    pub const ROW_HEIGHT: u32 = 42;
    pub const STATUS_HEIGHT: u32 = 28;
    pub const SCROLLBAR_WIDTH: u32 = 18;
    pub const SCROLLBAR_MIN_THUMB: u32 = 28;
}
