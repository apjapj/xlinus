//! Tap zones, for what browsers allow only inside a real tap or click: the
//! phone keyboard (to type a handle), sharing or copying a score, and opening
//! a link. Each frame the game tells web/xlinus-ui.js where those zones are
//! on screen; the page acts within the tap itself and reports back.
//! Desktop builds have none of this.

use macroquad::prelude::{Rect, Vec2};
use std::sync::Mutex;

pub(crate) enum Act {
    /// Tap to type: the hidden text field gets the focus (phones and tablets).
    Keyboard(String),
    /// Share (phones) or copy (elsewhere) this text, with the page's address.
    Share(String),
    /// Open this address in a new tab.
    Open(&'static str),
}

pub(crate) struct Zone {
    /// In playfield coordinates.
    pub(crate) rect: Rect,
    pub(crate) act: Act,
}

/// What the page reports.
#[derive(Debug, PartialEq)]
pub(crate) enum Event {
    /// The text field's contents changed; `enter` when the keyboard's Enter
    /// (or Done) was pressed.
    Typed { text: String, enter: bool },
    /// The text field gained or lost the focus.
    Focus(bool),
    /// A share went out (`shared`), was copied (`copied`) or failed.
    Shared(String),
}

pub(crate) fn parse(msg: &str) -> Option<Event> {
    let (kind, rest) = msg.split_once('\t').unwrap_or((msg, ""));
    Some(match kind {
        "typed" => Event::Typed { text: rest.to_string(), enter: false },
        "enter" => Event::Typed { text: rest.to_string(), enter: true },
        "focus" => Event::Focus(rest == "1"),
        "shared" => Event::Shared(rest.to_string()),
        _ => return None,
    })
}

/// The zones as the page reads them: one per line, `x y w h kind payload`,
/// in CSS pixels on the canvas.
pub(crate) fn encode(zones: &[Zone], to_screen: impl Fn(Vec2) -> Vec2) -> String {
    let mut out = String::new();
    for z in zones {
        let a = to_screen(Vec2::new(z.rect.x, z.rect.y));
        let b = to_screen(Vec2::new(z.rect.x + z.rect.w, z.rect.y + z.rect.h));
        let (kind, payload) = match &z.act {
            Act::Keyboard(t) => ("kb", t.as_str()),
            Act::Share(t) => ("share", t.as_str()),
            Act::Open(u) => ("open", *u),
        };
        let payload: String = payload.chars().filter(|c| *c != '\n').collect();
        out += &format!("{:.0} {:.0} {:.0} {:.0} {kind} {payload}\n", a.x.min(b.x), a.y.min(b.y), (b.x - a.x).abs(), (b.y - a.y).abs());
    }
    out
}

static LAST: Mutex<String> = Mutex::new(String::new());

/// Tells the page the zones for this frame (only when they changed).
pub(crate) fn set_zones(zones: &[Zone], to_screen: impl Fn(Vec2) -> Vec2) {
    let text = encode(zones, to_screen);
    let mut last = LAST.lock().unwrap();
    if *last != text {
        imp::zones(&text);
        *last = text;
    }
}

pub(crate) fn poll() -> Option<Event> {
    imp::poll().as_deref().and_then(parse)
}

/// Whether the screen is mainly touched (a phone or tablet).
pub(crate) fn touch() -> bool {
    imp::touch()
}

/// Whether the share menu can take a picture (phones, mostly): then the
/// final screen is captured once for it.
pub(crate) fn shares_pictures() -> bool {
    imp::shares_pictures()
}

/// Gives the page a picture of the final screen to share: `rgba` is
/// `w` × `h` pixels, top row first.
pub(crate) fn set_picture(rgba: &[u8], w: u32, h: u32) {
    imp::picture(rgba, w, h);
}

/// Cuts `rect` (device pixels, top-left origin) out of a screen grab whose
/// rows run bottom to top, as `get_screen_data` gives them; top row first.
pub(crate) fn crop_flipped(data: &[u8], width: usize, height: usize, rect: (usize, usize, usize, usize)) -> Vec<u8> {
    let (x, y, w, h) = rect;
    let w = w.min(width.saturating_sub(x));
    let h = h.min(height.saturating_sub(y));
    let mut out = Vec::with_capacity(w * h * 4);
    for row in y..y + h {
        let src = (height - 1 - row) * width + x;
        out.extend_from_slice(&data[src * 4..(src + w) * 4]);
    }
    out
}

#[cfg(target_arch = "wasm32")]
mod imp {
    // Provided by web/xlinus-ui.js.
    extern "C" {
        fn xl_ui_zones(ptr: *const u8, len: u32);
        fn xl_ui_poll_len() -> u32;
        fn xl_ui_poll_get(ptr: *mut u8, len: u32);
        fn xl_ui_touch() -> u32;
        fn xl_ui_files() -> u32;
        fn xl_ui_picture(ptr: *const u8, len: u32, w: u32, h: u32);
    }

    pub fn zones(text: &str) {
        unsafe { xl_ui_zones(text.as_ptr(), text.len() as u32) };
    }

    pub fn poll() -> Option<String> {
        let len = unsafe { xl_ui_poll_len() };
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        unsafe { xl_ui_poll_get(buf.as_mut_ptr(), len) };
        String::from_utf8(buf).ok()
    }

    pub fn touch() -> bool {
        unsafe { xl_ui_touch() == 1 }
    }

    pub fn shares_pictures() -> bool {
        unsafe { xl_ui_files() == 1 }
    }

    pub fn picture(rgba: &[u8], w: u32, h: u32) {
        unsafe { xl_ui_picture(rgba.as_ptr(), rgba.len() as u32, w, h) };
    }

    /// Tells miniquad's loader the plugin is in use. Matches `version` in
    /// web/xlinus-ui.js.
    #[no_mangle]
    pub extern "C" fn xlinus_ui_crate_version() -> u32 {
        1
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn zones(_text: &str) {}

    pub fn poll() -> Option<String> {
        None
    }

    pub fn touch() -> bool {
        false
    }

    pub fn shares_pictures() -> bool {
        false
    }

    pub fn picture(_rgba: &[u8], _w: u32, _h: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_go_out_in_screen_pixels() {
        let zones = [
            Zone { rect: Rect::new(10.0, 20.0, 100.0, 30.0), act: Act::Share("Linux took my lab\nfast".into()) },
            Zone { rect: Rect::new(0.0, 0.0, 50.0, 10.0), act: Act::Open("privacy.html") },
        ];
        let text = encode(&zones, |p| p * 2.0 + Vec2::new(5.0, 0.0));
        assert_eq!(text, "25 40 200 60 share Linux took my labfast\n5 0 100 20 open privacy.html\n");
    }

    #[test]
    fn a_crop_of_a_bottom_up_grab_comes_out_top_down() {
        // 3 × 3 pixels, bottom row first; each pixel's red value is its row
        // counted from the top, its green its column.
        let mut data = vec![];
        for row_from_bottom in 0..3u8 {
            for col in 0..3u8 {
                data.extend_from_slice(&[2 - row_from_bottom, col, 0, 255]);
            }
        }
        let out = crop_flipped(&data, 3, 3, (1, 0, 2, 2));
        assert_eq!(out, [0, 1, 0, 255, 0, 2, 0, 255, 1, 1, 0, 255, 1, 2, 0, 255]);
        // A rectangle past the edge is clipped.
        assert_eq!(crop_flipped(&data, 3, 3, (2, 2, 5, 5)), [2, 2, 0, 255]);
    }

    #[test]
    fn events_from_the_page() {
        assert_eq!(parse("typed\tken"), Some(Event::Typed { text: "ken".into(), enter: false }));
        assert_eq!(parse("enter\tken thompson"), Some(Event::Typed { text: "ken thompson".into(), enter: true }));
        assert_eq!(parse("focus\t1"), Some(Event::Focus(true)));
        assert_eq!(parse("shared\tcopied"), Some(Event::Shared("copied".into())));
        assert_eq!(parse("nonsense"), None);
    }
}
