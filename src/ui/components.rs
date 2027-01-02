//! Componentes do explorador: barra superior, locais, lista e rolagem.

use crate::fs::FileEntry;
use crate::theme::{colors, layout};
use super::drawing::{draw_folder_icon, draw_text, draw_text_fit, fill_rect, hline};

pub fn draw_explorer(
    buf: &mut [u32],
    width: u32,
    height: u32,
    path: &str,
    entries: &[FileEntry],
    selected: Option<usize>,
    scroll_offset: usize,
    folder_icon: Option<&[u32]>,
) {
    buf.fill(colors::WINDOW_BG);
    draw_toolbar(buf, width, path);
    draw_list(buf, width, height, entries, selected, scroll_offset, folder_icon);
}

fn draw_toolbar(buf: &mut [u32], width: u32, path: &str) {
    fill_rect(buf, width, 0, 0, width, layout::TOOLBAR_HEIGHT, colors::TOOLBAR_BG);
    draw_button(buf, width, 8, "<", colors::TEXT);
    draw_button(buf, width, 48, "/", colors::ACCENT);
    fill_rect(buf, width, 92, 8, width.saturating_sub(104), 28, colors::ADDRESS_BG);
    draw_text_fit(buf, width, 104, 18, path, colors::TEXT, width.saturating_sub(116));
    hline(buf, width, 0, layout::TOOLBAR_HEIGHT - 1, width, colors::BORDER);
}

fn draw_button(buf: &mut [u32], width: u32, x: u32, label: &str, color: u32) {
    fill_rect(buf, width, x, 6, 34, 32, colors::BUTTON_BG);
    draw_text(buf, width, x + 13, 18, label, color);
}

fn draw_list(
    buf: &mut [u32], width: u32, height: u32, entries: &[FileEntry],
    selected: Option<usize>, scroll_offset: usize, folder_icon: Option<&[u32]>,
) {
    let left = 0;
    let right = width.saturating_sub(layout::SCROLLBAR_WIDTH);
    let list_width = right.saturating_sub(left);
    let header_y = layout::TOOLBAR_HEIGHT;
    fill_rect(buf, width, left, header_y, list_width, layout::LIST_HEADER_HEIGHT, colors::HEADER_BG);
    draw_text(buf, width, left + 18, header_y + 10, "NAME", colors::MUTED);
    draw_text(buf, width, right.saturating_sub(150), header_y + 10, "TYPE", colors::MUTED);
    hline(buf, width, left, header_y + layout::LIST_HEADER_HEIGHT - 1, list_width, colors::BORDER);

    let rows_y = header_y + layout::LIST_HEADER_HEIGHT;
    let bottom = height.saturating_sub(layout::STATUS_HEIGHT);
    let visible = bottom.saturating_sub(rows_y) as usize / layout::ROW_HEIGHT as usize;
    for (shown, (index, entry)) in entries.iter().enumerate().skip(scroll_offset).take(visible).enumerate() {
        let y = rows_y + shown as u32 * layout::ROW_HEIGHT;
        if selected == Some(index) {
            fill_rect(buf, width, left + 1, y, list_width.saturating_sub(1), layout::ROW_HEIGHT, colors::ROW_SELECTED);
        }
        if entry.is_directory {
            if let Some(icon) = folder_icon {
                draw_folder_icon(buf, width, left + 14, y + 6, icon);
            } else {
                draw_fallback_folder(buf, width, left + 14, y + 9);
            }
        } else {
            draw_file_icon(buf, width, left + 20, y + 8, entry.is_executable());
        }
        let name_color = if entry.is_directory { colors::TEXT } else { colors::TEXT_SECONDARY };
        let name_width = right.saturating_sub(left + 220);
        draw_text_fit(buf, width, left + 62, y + 17, &entry.name, name_color, name_width);
        draw_text(buf, width, right.saturating_sub(150), y + 17,
            if entry.is_directory { "Folder" } else if entry.is_executable() { "Program" } else { "File" }, colors::MUTED);
        hline(buf, width, left, y + layout::ROW_HEIGHT - 1, list_width, colors::ROW_BORDER);
    }

    if entries.is_empty() {
        draw_text(buf, width, left + 24, rows_y + 20, "This folder is empty", colors::MUTED);
    }
    draw_scrollbar(buf, width, height, entries.len(), visible, scroll_offset);
    let status_y = height.saturating_sub(layout::STATUS_HEIGHT);
    fill_rect(buf, width, left, status_y, width.saturating_sub(left), layout::STATUS_HEIGHT, colors::STATUS_BG);
    let summary = alloc::format!("{} items", entries.len());
    draw_text(buf, width, left + 16, status_y + 8, &summary, colors::MUTED);
}

fn draw_fallback_folder(buf: &mut [u32], width: u32, x: u32, y: u32) {
    fill_rect(buf, width, x, y + 2, 30, 19, colors::FOLDER);
    fill_rect(buf, width, x + 2, y, 13, 5, colors::FOLDER);
}

fn draw_file_icon(buf: &mut [u32], width: u32, x: u32, y: u32, executable: bool) {
    let color = if executable { colors::EXECUTABLE } else { colors::FILE };
    fill_rect(buf, width, x, y, 20, 25, color);
    hline(buf, width, x + 4, y + 8, 12, colors::WINDOW_BG);
    hline(buf, width, x + 4, y + 13, 12, colors::WINDOW_BG);
    hline(buf, width, x + 4, y + 18, 9, colors::WINDOW_BG);
}

fn draw_scrollbar(buf: &mut [u32], width: u32, height: u32, count: usize, visible: usize, offset: usize) {
    let x = width.saturating_sub(layout::SCROLLBAR_WIDTH);
    let top = layout::TOOLBAR_HEIGHT + layout::LIST_HEADER_HEIGHT;
    let bottom = height.saturating_sub(layout::STATUS_HEIGHT);
    let track_h = bottom.saturating_sub(top);
    fill_rect(buf, width, x, top, layout::SCROLLBAR_WIDTH, track_h, colors::SCROLL_TRACK);
    if count <= visible || visible == 0 || track_h == 0 { return; }
    let thumb_h = ((track_h as u64 * visible as u64 / count as u64) as u32)
        .max(layout::SCROLLBAR_MIN_THUMB).min(track_h);
    let travel = track_h.saturating_sub(thumb_h);
    let max_offset = count - visible;
    let thumb_y = top + if max_offset == 0 { 0 } else {
        (travel as u64 * offset.min(max_offset) as u64 / max_offset as u64) as u32
    };
    fill_rect(buf, width, x + 3, thumb_y, layout::SCROLLBAR_WIDTH - 6, thumb_h, colors::SCROLL_THUMB);
}
