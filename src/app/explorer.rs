//! Estado, navegação e entrada do explorador.

use alloc::string::String;
use alloc::vec::Vec;
use redpowder::fs::File;
use redpowder::syscall::SysResult;
use redpowder::window::Window;

use crate::fs::{list_directory, FileEntry};
use crate::theme::layout;
use crate::ui::draw_explorer;

const FOLDER_ICON_PATH: &str = "/apps/system/index/assets/folder.argb";
const FOLDER_ICON_SIDE: usize = 32;
const DOUBLE_CLICK_MS: u64 = 450;

pub struct Explorer {
    window: Window,
    current_path: String,
    entries: Vec<FileEntry>,
    width: u32,
    height: u32,
    selected: Option<usize>,
    scroll_offset: usize,
    folder_icon: Option<Vec<u32>>,
    last_click: Option<(usize, u64)>,
    dirty: bool,
}

impl Explorer {
    pub fn new() -> SysResult<Self> {
        let width = 960;
        let height = 640;
        let window = Window::create(90, 44, width, height, "Index")?;
        let mut explorer = Self {
            window,
            current_path: String::from("/"),
            entries: Vec::new(),
            width,
            height,
            selected: None,
            scroll_offset: 0,
            folder_icon: Self::load_folder_icon(),
            last_click: None,
            dirty: true,
        };
        explorer.load_directory();
        Ok(explorer)
    }

    fn load_folder_icon() -> Option<Vec<u32>> {
        let file = File::open(FOLDER_ICON_PATH).ok()?;
        let mut raw = [0u8; FOLDER_ICON_SIDE * FOLDER_ICON_SIDE * 4];
        file.read_exact(&mut raw).ok()?;
        Some(
            raw.chunks_exact(4)
                .map(|pixel| u32::from_le_bytes([pixel[0], pixel[1], pixel[2], pixel[3]]))
                .collect(),
        )
    }

    fn load_directory(&mut self) {
        match list_directory(&self.current_path) {
            Ok(entries) => {
                self.entries = entries;
                self.selected = None;
                self.scroll_offset = 0;
                self.last_click = None;
                self.dirty = true;
            }
            Err(error) => {
                redpowder::println!("[Index] Falha ao listar {}: {:?}", self.current_path, error);
                self.entries.clear();
                self.selected = None;
                self.scroll_offset = 0;
                self.dirty = true;
            }
        }
    }

    fn navigate_to(&mut self, path: &str) {
        let normalized = normalize_path(path);
        if normalized == self.current_path {
            return;
        }
        match list_directory(&normalized) {
            Ok(entries) => {
                self.current_path = normalized;
                self.entries = entries;
                self.selected = None;
                self.scroll_offset = 0;
                self.last_click = None;
                self.dirty = true;
            }
            Err(error) => {
                redpowder::println!("[Index] Falha ao abrir {}: {:?}", normalized, error);
            }
        }
    }

    fn navigate_up(&mut self) {
        if self.current_path == "/" {
            return;
        }
        let parent = self.current_path.rfind('/').unwrap_or(0);
        let path = if parent == 0 {
            String::from("/")
        } else {
            String::from(&self.current_path[..parent])
        };
        self.navigate_to(&path);
    }

    fn enter_entry(&mut self, index: usize) {
        if let Some(entry) = self.entries.get(index) {
            if entry.is_directory {
                let path = if self.current_path == "/" {
                    alloc::format!("/{}", entry.name)
                } else {
                    alloc::format!("{}/{}", self.current_path, entry.name)
                };
                self.navigate_to(&path);
            } else {
                redpowder::println!("[Index] Arquivo selecionado: {}", entry.name);
            }
        }
    }

    fn visible_rows(&self) -> usize {
        let reserved = layout::TOOLBAR_HEIGHT + layout::LIST_HEADER_HEIGHT + layout::STATUS_HEIGHT;
        self.height.saturating_sub(reserved) as usize / layout::ROW_HEIGHT as usize
    }

    fn max_scroll(&self) -> usize {
        self.entries.len().saturating_sub(self.visible_rows())
    }

    fn set_scroll(&mut self, offset: usize) {
        let next = offset.min(self.max_scroll());
        if self.scroll_offset != next {
            self.scroll_offset = next;
            self.dirty = true;
        }
    }

    fn keep_selection_visible(&mut self) {
        let visible = self.visible_rows().max(1);
        if let Some(index) = self.selected {
            if index < self.scroll_offset {
                self.set_scroll(index);
            } else if index >= self.scroll_offset + visible {
                self.set_scroll(index + 1 - visible);
            }
        }
    }

    fn redraw(&mut self) {
        draw_explorer(
            self.window.buffer(),
            self.width,
            self.height,
            &self.current_path,
            &self.entries,
            self.selected,
            self.scroll_offset,
            self.folder_icon.as_deref(),
        );
        let _ = self.window.present();
    }

    pub fn run(&mut self) -> ! {
        loop {
            self.process_events();
            if self.dirty {
                self.redraw();
                self.dirty = false;
            }
            let _ = redpowder::time::sleep(16);
        }
    }

    fn process_events(&mut self) {
        use redpowder::event::{event_type, Event};
        while let Some(event) = self.window.next_event() {
            match event {
                Event::Close => {
                    let _ = self.window.destroy();
                    redpowder::process::exit(0);
                }
                Event::Resize(size) => {
                    self.width = size.width;
                    self.height = size.height;
                    self.set_scroll(self.scroll_offset);
                    self.dirty = true;
                }
                Event::Input(input) if input.event_type == event_type::KEY_DOWN => {
                    self.handle_key(input.param1);
                }
                Event::Input(input) if input.event_type == event_type::MOUSE_DOWN => {
                    let x = input.param1 as i32;
                    let y = (input.param2 >> 16) as u16 as i32;
                    let buttons = input.param2 & 0xffff;
                    if buttons & 0x01 != 0 {
                        self.handle_click(x, y);
                    }
                }
                _ => {}
            }
        }
    }

    fn handle_key(&mut self, key: u32) {
        match key {
            14 => self.navigate_up(),
            28 => {
                if let Some(index) = self.selected {
                    self.enter_entry(index);
                }
            }
            72 => {
                if let Some(index) = self.selected {
                    self.selected = Some(index.saturating_sub(1));
                } else if !self.entries.is_empty() {
                    self.selected = Some(0);
                }
                self.keep_selection_visible();
                self.dirty = true;
            }
            80 => {
                if let Some(index) = self.selected {
                    if index + 1 < self.entries.len() {
                        self.selected = Some(index + 1);
                    }
                } else if !self.entries.is_empty() {
                    self.selected = Some(0);
                }
                self.keep_selection_visible();
                self.dirty = true;
            }
            73 => self.set_scroll(self.scroll_offset.saturating_sub(self.visible_rows().max(1))),
            81 => self.set_scroll(self.scroll_offset + self.visible_rows().max(1)),
            1 => {
                let _ = self.window.destroy();
                redpowder::process::exit(0);
            }
            _ => {}
        }
    }

    fn handle_click(&mut self, x: i32, y: i32) {
        if y < 0 || x < 0 {
            return;
        }
        let x = x as u32;
        let y = y as u32;
        if y < layout::TOOLBAR_HEIGHT {
            if x < 42 {
                self.navigate_up();
            } else if x < 84 {
                self.navigate_to("/");
            }
            return;
        }

        let list_right = self.width.saturating_sub(layout::SCROLLBAR_WIDTH);
        if x >= list_right {
            let offset = scrollbar_click(
                y,
                self.height,
                self.entries.len(),
                self.visible_rows(),
            );
            self.set_scroll(offset);
            return;
        }

        let list_y = layout::TOOLBAR_HEIGHT + layout::LIST_HEADER_HEIGHT;
        if y < list_y || y >= self.height.saturating_sub(layout::STATUS_HEIGHT) {
            return;
        }
        let index = self.scroll_offset + ((y - list_y) / layout::ROW_HEIGHT) as usize;
        if index >= self.entries.len() {
            return;
        }

        let now = redpowder::time::clock().ok();
        let is_double = match (self.last_click, now) {
            (Some((previous, when)), Some(now)) => {
                previous == index && now.saturating_sub(when) <= DOUBLE_CLICK_MS
            }
            _ => false,
        };
        if is_double {
            self.last_click = None;
            self.enter_entry(index);
        } else {
            self.selected = Some(index);
            self.last_click = now.map(|when| (index, when));
            self.dirty = true;
        }
    }
}

fn scrollbar_click(y: u32, height: u32, count: usize, visible: usize) -> usize {
    let top = layout::TOOLBAR_HEIGHT + layout::LIST_HEADER_HEIGHT;
    let bottom = height.saturating_sub(layout::STATUS_HEIGHT);
    let track = bottom.saturating_sub(top).max(1);
    let max_scroll = count.saturating_sub(visible);
    if y <= top {
        return 0;
    }
    if y >= bottom {
        return max_scroll;
    }
    let position = ((y - top) as u64 * max_scroll as u64 / track as u64) as usize;
    position
}

fn normalize_path(path: &str) -> String {
    if path.is_empty() || path == "/" {
        return String::from("/");
    }
    let mut result = String::new();
    for part in path.split('/').filter(|part| !part.is_empty() && *part != ".") {
        if part == ".." {
            if let Some(pos) = result.rfind('/') {
                result.truncate(pos);
            }
        } else {
            result.push('/');
            result.push_str(part);
        }
    }
    if result.is_empty() { String::from("/") } else { result }
}
