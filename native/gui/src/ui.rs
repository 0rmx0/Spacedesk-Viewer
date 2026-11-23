//! Minimal immediate-mode UI for the home menu: labels, buttons, text fields,
//! checkboxes and dropdowns, drawn with the GL renderer. Interaction state
//! (mouse position/button, queued characters/keys) is fed once per frame via
//! [`Ui::begin`]; widgets then both react and draw.
//!
//! Palette and radii come from the Figcraft design tokens
//! (`design/home-menu.figcraft`, dark_modern preset).

use crate::gl::Renderer;

const fn c(r: u8, g: u8, b: u8, a: u8) -> [f32; 4] {
    [
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    ]
}

pub const COL_BG: [f32; 4] = c(0x09, 0x09, 0x0B, 0xFF); // canvas
pub const COL_PANEL: [f32; 4] = c(0x18, 0x18, 0x1B, 0xFF); // cards
pub const COL_FIELD: [f32; 4] = c(0x27, 0x27, 0x2A, 0xFF); // inputs / secondary buttons
pub const COL_BORDER: [f32; 4] = c(0x3F, 0x3F, 0x46, 0xFF); // hover / modal outline
pub const COL_BORDER_SOFT: [f32; 4] = c(0x27, 0x27, 0x2A, 0xFF); // dividers
pub const COL_BORDER_FOCUS: [f32; 4] = c(0x63, 0x66, 0xF1, 0xFF); // focus ring
pub const COL_BTN: [f32; 4] = c(0x27, 0x27, 0x2A, 0xFF);
pub const COL_BTN_HOT: [f32; 4] = c(0x3F, 0x3F, 0x46, 0xFF);
pub const COL_BTN_PRESS: [f32; 4] = c(0x1F, 0x1F, 0x23, 0xFF);
pub const COL_ACCENT: [f32; 4] = c(0x63, 0x66, 0xF1, 0xFF); // brand primary
pub const COL_ACCENT_HOT: [f32; 4] = c(0x81, 0x8C, 0xF8, 0xFF);
pub const COL_ACCENT_PRESS: [f32; 4] = c(0x4F, 0x46, 0xE5, 0xFF);
pub const COL_TEXT: [f32; 4] = c(0xFA, 0xFA, 0xFA, 0xFF);
pub const COL_TEXT_DIM: [f32; 4] = c(0xA1, 0xA1, 0xAA, 0xFF);
pub const COL_TEXT_FAINT: [f32; 4] = c(0x71, 0x71, 0x7A, 0xFF); // placeholders, section labels
pub const COL_OK: [f32; 4] = c(0x34, 0xD3, 0x99, 0xFF);
pub const COL_OK_BG: [f32; 4] = c(0x34, 0xD3, 0x99, 0x1F); // ~12% alpha
pub const COL_ERR: [f32; 4] = c(0xF8, 0x71, 0x71, 0xFF);
pub const COL_ERR_BG: [f32; 4] = c(0xF8, 0x71, 0x71, 0x1F);
pub const COL_SCRIM: [f32; 4] = c(0x0F, 0x17, 0x2A, 0x73); // #0F172A @ 45%

pub const FIELD_H: f32 = 40.0;
pub const RADIUS_CTRL: f32 = 10.0;
pub const RADIUS_BTN: f32 = 12.0;
pub const RADIUS_CARD: f32 = 16.0;

/// Baseline y for text of `scale` vertically centered in a box at `y`, `h` tall.
pub fn baseline(y: f32, h: f32, scale: f32) -> f32 {
    y + h / 2.0 + 7.0 * scale
}

/// Rounded rectangle approximated with horizontal slices (the GL renderer only
/// has axis-aligned rects). `rad` is clamped to half the smaller dimension.
pub fn draw_rounded(r: &Renderer, x: f32, y: f32, w: f32, h: f32, rad: f32, color: [f32; 4]) {
    let rad = rad.max(0.0).min(w / 2.0).min(h / 2.0);
    if rad <= 0.5 || w <= 0.0 || h <= 0.0 {
        unsafe { r.draw_rect(x, y, w, h, color) };
        return;
    }
    unsafe {
        r.draw_rect(x, y + rad, w, h - 2.0 * rad, color);
        let steps = (rad / 2.0).ceil().max(1.0) as i32;
        let sh = rad / steps as f32;
        for i in 0..steps {
            let mid = (i as f32 + 0.5) * sh;
            let inset = rad - (rad * rad - (rad - mid) * (rad - mid)).max(0.0).sqrt();
            let ww = (w - 2.0 * inset).max(0.0);
            r.draw_rect(x + inset, y + i as f32 * sh, ww, sh + 0.5, color);
            r.draw_rect(
                x + inset,
                y + h - (i as f32 + 1.0) * sh,
                ww,
                sh + 0.5,
                color,
            );
        }
    }
}

/// Rounded-rect outline (same slicing as [`draw_rounded`]).
#[allow(clippy::too_many_arguments)]
pub fn draw_rounded_border(
    r: &Renderer,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rad: f32,
    t: f32,
    color: [f32; 4],
) {
    let rad = rad.max(0.0).min(w / 2.0).min(h / 2.0);
    if rad <= 0.5 || w <= 0.0 || h <= 0.0 {
        unsafe {
            r.draw_rect(x, y, w, t, color);
            r.draw_rect(x, y + h - t, w, t, color);
            r.draw_rect(x, y, t, h, color);
            r.draw_rect(x + w - t, y, t, h, color);
        }
        return;
    }
    unsafe {
        r.draw_rect(x + rad, y, w - 2.0 * rad, t, color);
        r.draw_rect(x + rad, y + h - t, w - 2.0 * rad, t, color);
        r.draw_rect(x, y + rad, t, h - 2.0 * rad, color);
        r.draw_rect(x + w - t, y + rad, t, h - 2.0 * rad, color);
        let steps = (rad / 2.0).ceil().max(1.0) as i32;
        let sh = rad / steps as f32;
        for i in 0..steps {
            let mid = (i as f32 + 0.5) * sh;
            let inset = rad - (rad * rad - (rad - mid) * (rad - mid)).max(0.0).sqrt();
            // top edge
            r.draw_rect(
                x + inset,
                y + i as f32 * sh,
                w - 2.0 * inset,
                t.min(sh),
                color,
            );
            // bottom edge
            r.draw_rect(
                x + inset,
                y + h - (i as f32 + 1.0) * sh - t.min(sh) + sh,
                w - 2.0 * inset,
                t.min(sh),
                color,
            );
            // left edge
            r.draw_rect(
                x + i as f32 * sh,
                y + inset,
                t.min(sh),
                h - 2.0 * inset,
                color,
            );
            // right edge
            r.draw_rect(
                x + w - (i as f32 + 1.0) * sh - t.min(sh) + sh,
                y + inset,
                t.min(sh),
                h - 2.0 * inset,
                color,
            );
        }
    }
}

/// Small filled triangle (dropdown chevron), centered at `cx`, pointing down
/// when `down` else up.
pub fn draw_chevron(r: &Renderer, cx: f32, cy: f32, w: f32, h: f32, down: bool, color: [f32; 4]) {
    let steps = (h / 2.0).ceil().max(1.0) as i32;
    let sh = h / steps as f32;
    unsafe {
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let ww = if down { w * (1.0 - t) } else { w * t };
            let yy = if down {
                cy + i as f32 * sh
            } else {
                cy + h - (i as f32 + 1.0) * sh
            };
            r.draw_rect(cx - ww / 2.0, yy, ww.max(1.0), sh + 0.5, color);
        }
    }
}

struct PopupDraw {
    x: f32,
    y: f32,
    w: f32,
    options: &'static [&'static str],
    sel: usize,
}

/// id of the invisible full-viewport scrim layer used while the settings
/// modal is open (clicking it closes the modal)
const ID_SCRIM: u32 = 98;

pub struct Ui {
    pub mouse: (f32, f32),
    pub down: bool,
    prev_down: bool,
    pressed: u32,
    released: u32,
    pub focus: u32,
    pub open_popup: u32,
    /// rect (x, y, w, h) of the open popup's item list, used to block
    /// hit-testing of widgets underneath the popup
    popup_rect: (f32, f32, f32, f32),
    popups: Vec<PopupDraw>,
    pub chars: Vec<char>,
    pub backspace: bool,
    pub enter: bool,
    pub frame: u64,
    hot: u32,
    /// true while the settings modal is open: base-menu widgets (ids < 100,
    /// except the scrim) are then drawn but ignore input
    pub modal_open: bool,
}

impl Ui {
    pub fn new() -> Ui {
        Ui {
            mouse: (0.0, 0.0),
            down: false,
            prev_down: false,
            pressed: 0,
            released: 0,
            focus: 0,
            open_popup: 0,
            popup_rect: (0.0, 0.0, 0.0, 0.0),
            popups: Vec::new(),
            chars: Vec::new(),
            backspace: false,
            enter: false,
            frame: 0,
            hot: 0,
            modal_open: false,
        }
    }

    /// Feed per-frame input. `clicked` is derived from the button transition.
    pub fn begin(
        &mut self,
        mouse: (f32, f32),
        down: bool,
        chars: Vec<char>,
        backspace: bool,
        enter: bool,
    ) {
        let clicked = self.prev_down && !down;
        self.released = if clicked { self.pressed } else { 0 };
        if clicked {
            self.focus = 0;
        }
        self.popups.clear();
        if !down {
            self.pressed = 0;
        }
        self.prev_down = down;
        self.mouse = mouse;
        self.down = down;
        self.chars = chars;
        self.backspace = backspace;
        self.enter = enter;
        self.hot = 0;
        self.frame += 1;
    }

    pub fn close_popup(&mut self) {
        self.open_popup = 0;
        self.popup_rect = (0.0, 0.0, 0.0, 0.0);
    }

    /// Click on the modal scrim (full viewport) while the modal is open.
    pub fn scrim_click(&mut self, vw: f32, vh: f32) -> bool {
        let inside = self.hit(ID_SCRIM, 0.0, 0.0, vw, vh);
        self.take_click(ID_SCRIM, inside)
    }

    fn hit(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32) -> bool {
        // while the settings modal is open, base-menu widgets ignore input
        if self.modal_open && id < 100 && id != ID_SCRIM {
            return false;
        }
        // while a popup is open, widgets underneath it must not capture input
        if self.open_popup != 0 && id != self.open_popup && id / 1000 != self.open_popup {
            let (px, py, pw, ph) = self.popup_rect;
            if self.mouse.0 >= px
                && self.mouse.0 < px + pw
                && self.mouse.1 >= py
                && self.mouse.1 < py + ph
            {
                return false;
            }
        }
        let inside =
            self.mouse.0 >= x && self.mouse.0 < x + w && self.mouse.1 >= y && self.mouse.1 < y + h;
        if inside && self.hot == 0 {
            self.hot = id;
        }
        if inside && self.down {
            self.pressed = id;
        }
        inside
    }

    fn take_click(&mut self, id: u32, inside: bool) -> bool {
        if self.released == id && inside {
            self.released = 0;
            true
        } else {
            false
        }
    }

    /// Returns true on click.
    #[allow(clippy::too_many_arguments)]
    pub fn button(
        &mut self,
        r: &Renderer,
        id: u32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        accent: bool,
    ) -> bool {
        let inside = self.hit(id, x, y, w, h);
        let clicked = self.take_click(id, inside);
        let rad = if h >= 40.0 { RADIUS_BTN } else { RADIUS_CTRL };
        let bg = if self.pressed == id && inside {
            if accent {
                COL_ACCENT_PRESS
            } else {
                COL_BTN_PRESS
            }
        } else if self.hot == id {
            if accent {
                COL_ACCENT_HOT
            } else {
                COL_BTN_HOT
            }
        } else if accent {
            COL_ACCENT
        } else {
            COL_BTN
        };
        let fg = if accent { COL_TEXT } else { COL_TEXT_DIM };
        draw_rounded(r, x, y, w, h, rad, bg);
        if !accent {
            draw_rounded_border(r, x, y, w, h, rad, 1.0, COL_BORDER_SOFT);
        }
        let tw = r.text_width(1.0, label);
        unsafe {
            r.draw_text(x + (w - tw) / 2.0, baseline(y, h, 1.0), 1.0, label, fg);
        }
        clicked
    }

    /// Returns true when Enter was pressed while focused.
    #[allow(clippy::too_many_arguments)]
    pub fn text_field(
        &mut self,
        r: &Renderer,
        id: u32,
        x: f32,
        y: f32,
        w: f32,
        buf: &mut String,
        numeric: bool,
        placeholder: &str,
    ) -> bool {
        let inside = self.hit(id, x, y, w, FIELD_H);
        if self.take_click(id, inside) {
            self.focus = id;
        }
        let focused = self.focus == id;
        if focused {
            for c in self.chars.drain(..) {
                if c.is_control() {
                    continue;
                }
                if numeric && !c.is_ascii_digit() {
                    continue;
                }
                if buf.len() < 40 {
                    buf.push(c);
                }
            }
            if self.backspace {
                buf.pop();
            }
        }
        let enter = focused && self.enter;
        draw_rounded(r, x, y, w, FIELD_H, RADIUS_CTRL, COL_FIELD);
        if focused {
            draw_rounded_border(r, x, y, w, FIELD_H, RADIUS_CTRL, 2.0, COL_BORDER_FOCUS);
        } else if self.hot == id {
            draw_rounded_border(r, x, y, w, FIELD_H, RADIUS_CTRL, 1.0, COL_BORDER);
        }
        let shown = if buf.is_empty() {
            placeholder.to_string()
        } else {
            buf.clone()
        };
        let col = if buf.is_empty() {
            COL_TEXT_FAINT
        } else {
            COL_TEXT
        };
        unsafe {
            r.draw_text(x + 12.0, baseline(y, FIELD_H, 1.0), 1.0, &shown, col);
            if focused && self.frame % 60 < 35 {
                let tw = r.text_width(1.0, buf);
                r.draw_rect(x + 13.0 + tw, y + 10.0, 2.0, FIELD_H - 20.0, COL_TEXT);
            }
        }
        enter
    }

    pub fn checkbox(
        &mut self,
        r: &Renderer,
        id: u32,
        x: f32,
        y: f32,
        label: &str,
        checked: &mut bool,
    ) {
        let inside = self.hit(id, x, y, 18.0, 18.0);
        if self.take_click(id, inside) {
            *checked = !*checked;
        }
        draw_rounded(r, x, y, 18.0, 18.0, 5.0, COL_FIELD);
        if self.hot == id {
            draw_rounded_border(r, x, y, 18.0, 18.0, 5.0, 1.0, COL_BORDER_FOCUS);
        }
        if *checked {
            draw_rounded(r, x + 4.0, y + 4.0, 10.0, 10.0, 3.0, COL_ACCENT);
        }
        unsafe {
            r.draw_text(x + 26.0, baseline(y, 18.0, 1.0), 1.0, label, COL_TEXT);
        }
    }

    /// Returns true when the selection changed. The open popup is *drawn*
    /// later via [`Ui::draw_popups`] so it stays on top of other widgets.
    #[allow(clippy::too_many_arguments)]
    pub fn dropdown(
        &mut self,
        r: &Renderer,
        id: u32,
        x: f32,
        y: f32,
        w: f32,
        options: &'static [&'static str],
        sel: &mut usize,
    ) -> bool {
        let inside = self.hit(id, x, y, w, FIELD_H);
        if self.take_click(id, inside) {
            self.open_popup = if self.open_popup == id { 0 } else { id };
        }
        let open = self.open_popup == id;
        draw_rounded(r, x, y, w, FIELD_H, RADIUS_CTRL, COL_FIELD);
        if open || self.hot == id {
            draw_rounded_border(r, x, y, w, FIELD_H, RADIUS_CTRL, 1.0, COL_BORDER_FOCUS);
        }
        let cur = options.get(*sel).copied().unwrap_or("");
        unsafe {
            r.draw_text(x + 12.0, baseline(y, FIELD_H, 1.0), 1.0, cur, COL_TEXT);
        }
        draw_chevron(
            r,
            x + w - 18.0,
            y + FIELD_H / 2.0 - 3.0,
            10.0,
            6.0,
            !open,
            COL_TEXT_DIM,
        );
        let mut changed = false;
        if open {
            for (i, _opt) in options.iter().enumerate() {
                let oy = y + FIELD_H + 4.0 + i as f32 * FIELD_H;
                let iid = id.wrapping_mul(1000).wrapping_add(i as u32 + 1);
                let inside = self.hit(iid, x, oy, w, FIELD_H);
                if self.take_click(iid, inside) {
                    if *sel != i {
                        *sel = i;
                        changed = true;
                    }
                    self.open_popup = 0;
                }
            }
            // a click that was not consumed by the header or an item closes the popup
            if self.open_popup == id && self.released != 0 {
                self.open_popup = 0;
            }
            if self.open_popup == id {
                self.popup_rect = (x, y + FIELD_H + 4.0, w, options.len() as f32 * FIELD_H);
                self.popups.push(PopupDraw {
                    x,
                    y,
                    w,
                    options,
                    sel: *sel,
                });
            } else if self.open_popup == 0 {
                self.popup_rect = (0.0, 0.0, 0.0, 0.0);
            }
        }
        changed
    }

    /// Draw all open dropdown popups on top of everything else.
    pub fn draw_popups(&mut self, r: &Renderer) {
        let popups = std::mem::take(&mut self.popups);
        for p in &popups {
            let n = p.options.len() as f32;
            let py = p.y + FIELD_H + 4.0;
            let ph = n * FIELD_H;
            draw_rounded(r, p.x, py, p.w, ph, RADIUS_CTRL, COL_FIELD);
            draw_rounded_border(r, p.x, py, p.w, ph, RADIUS_CTRL, 1.0, COL_BORDER);
            for (i, opt) in p.options.iter().enumerate() {
                let oy = py + i as f32 * FIELD_H;
                let hov = self.mouse.0 >= p.x
                    && self.mouse.0 < p.x + p.w
                    && self.mouse.1 >= oy
                    && self.mouse.1 < oy + FIELD_H;
                if hov {
                    draw_rounded(
                        r,
                        p.x + 2.0,
                        oy + 2.0,
                        p.w - 4.0,
                        FIELD_H - 4.0,
                        8.0,
                        COL_BTN_HOT,
                    );
                }
                if i == p.sel {
                    draw_rounded(r, p.x + 3.0, oy + 4.0, 3.0, FIELD_H - 8.0, 1.5, COL_ACCENT);
                }
                unsafe {
                    r.draw_text(p.x + 14.0, baseline(oy, FIELD_H, 1.0), 1.0, opt, COL_TEXT);
                }
            }
        }
        self.popups = popups;
    }
}
