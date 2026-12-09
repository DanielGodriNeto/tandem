//! Menus and dropdowns live in the UI webview, which sits below the page views.
//! While a popup is open the UI view is raised to the top and clipped (window region) to the
//! popup rects, so the popup shows above a visible page and every click outside it reaches the
//! page. A page click cannot reach the UI, so a small poller reports mouse presses and the
//! window closes the popup when the press landed outside its rects.

use crate::engine::Bounds;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

/// Rect in physical pixels of the window client area: left, top, right, bottom.
pub type PxRect = [i32; 4];

/// Popups open over the page; the poller only reports presses while this is set.
pub static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Logical popup rects to physical pixels, rounded outward so no edge pixel is cut.
pub fn to_physical(rects: &[Bounds], scale: f64) -> Vec<PxRect> {
    rects
        .iter()
        .filter(|r| r.width >= 1.0 && r.height >= 1.0)
        .map(|r| {
            [
                (r.x * scale).floor() as i32,
                (r.y * scale).floor() as i32,
                ((r.x + r.width) * scale).ceil() as i32,
                ((r.y + r.height) * scale).ceil() as i32,
            ]
        })
        .collect()
}

/// What the raised UI layer shows: the whole window minus the page views, plus the popups.
pub struct Cover {
    pub window: (i32, i32),
    pub cutouts: Vec<PxRect>,
    pub popups: Vec<PxRect>,
}

/// Whether the client-area point lies inside any rect.
pub fn contains(rects: &[PxRect], x: i32, y: i32) -> bool {
    rects.iter().any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3])
}

type Hwnd = *mut c_void;
type Hrgn = *mut c_void;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

const HWND_TOP: Hwnd = std::ptr::null_mut();
const HWND_BOTTOM: Hwnd = 1 as Hwnd;
const SWP_FLAGS: u32 = 0x0001 | 0x0002 | 0x0010; // NOSIZE | NOMOVE | NOACTIVATE
const RGN_OR: i32 = 2;
const RGN_DIFF: i32 = 4;
const VK_LBUTTON: i32 = 0x01;
const VK_RBUTTON: i32 = 0x02;

#[link(name = "user32")]
extern "system" {
    fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn SetWindowRgn(h: Hwnd, rgn: Hrgn, redraw: i32) -> i32;
    fn GetCursorPos(p: *mut Point) -> i32;
    fn GetAsyncKeyState(key: i32) -> i16;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateRectRgn(l: i32, t: i32, r: i32, b: i32) -> Hrgn;
    fn CombineRgn(dst: Hrgn, a: Hrgn, b: Hrgn, mode: i32) -> i32;
    fn DeleteObject(o: *mut c_void) -> i32;
}

/// Puts the UI view above the pages; it shows the chrome (outside the page views) and the popups.
pub fn raise_clipped(hwnd: isize, cover: &Cover) {
    let hwnd = hwnd as Hwnd;
    // SAFETY: hwnd is the live UI view; the region is freshly created and handed to the window,
    // which owns it after SetWindowRgn succeeds.
    unsafe {
        let union = CreateRectRgn(0, 0, cover.window.0, cover.window.1);
        for r in &cover.cutouts {
            combine(union, r, RGN_DIFF);
        }
        for r in &cover.popups {
            combine(union, r, RGN_OR);
        }
        if SetWindowRgn(hwnd, union, 1) == 0 {
            DeleteObject(union);
        }
        SetWindowPos(hwnd, HWND_TOP, 0, 0, 0, 0, SWP_FLAGS);
    }
}

/// SAFETY: `into` must be a live region.
unsafe fn combine(into: Hrgn, r: &PxRect, mode: i32) {
    let one = CreateRectRgn(r[0], r[1], r[2], r[3]);
    CombineRgn(into, into, one, mode);
    DeleteObject(one);
}

/// Puts the UI view back below the pages, unclipped.
pub fn lower_full(hwnd: isize) {
    let hwnd = hwnd as Hwnd;
    // SAFETY: hwnd is the live UI view; a null region removes the clip.
    unsafe {
        SetWindowRgn(hwnd, std::ptr::null_mut(), 1);
        SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_FLAGS);
    }
}

/// Whether a mouse button is down right now.
pub fn button_down() -> bool {
    // SAFETY: plain state query. The high bit means the key is down.
    unsafe { GetAsyncKeyState(VK_LBUTTON) < 0 || GetAsyncKeyState(VK_RBUTTON) < 0 }
}

/// Cursor position in screen pixels.
pub fn cursor() -> Option<(i32, i32)> {
    let mut p = Point { x: 0, y: 0 };
    // SAFETY: p is a valid out pointer.
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

/// Polls the mouse while popups are open and calls `on_press` on each new press.
pub fn spawn_press_poller(on_press: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        let mut was_down = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(15));
            if !ACTIVE.load(Ordering::Relaxed) {
                was_down = true; // a press that began before the popup opened is not an outside click
                continue;
            }
            let down = button_down();
            if down && !was_down {
                on_press();
            }
            was_down = down;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x: f64, y: f64, width: f64, height: f64) -> Bounds {
        Bounds { x, y, width, height }
    }

    #[test]
    fn physical_rects_scale_and_round_outward() {
        assert_eq!(to_physical(&[b(10.5, 20.0, 100.0, 50.25)], 1.5), vec![[15, 30, 166, 106]]);
    }

    #[test]
    fn empty_rects_are_dropped() {
        assert!(to_physical(&[b(0.0, 0.0, 0.0, 10.0)], 1.0).is_empty());
    }

    #[test]
    fn contains_is_half_open() {
        let r = [[10, 10, 20, 20]];
        assert!(contains(&r, 10, 10));
        assert!(contains(&r, 19, 19));
        assert!(!contains(&r, 20, 15));
        assert!(!contains(&r, 5, 15));
        assert!(!contains(&[], 1, 1));
    }
}
