//! Tray icon: a green dot while the microphone is live, a red dot while it is muted.

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::core::w;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW, NOTIFY_ICON_MESSAGE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIcon, CreatePopupMenu, DestroyMenu, GetCursorPos, SetForegroundWindow,
    TrackPopupMenu, HICON, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP,
};

/// Message the tray icon sends to the window when it is clicked.
pub const WM_TRAY: u32 = WM_APP + 1;

const MENU_EXIT: usize = 1;

static ICON_LIVE: AtomicIsize = AtomicIsize::new(0);
static ICON_MUTED: AtomicIsize = AtomicIsize::new(0);

/// Adds the icon to the tray. Call again if Explorer restarts.
pub fn add(hwnd: HWND, muted: bool) {
    if ICON_LIVE.load(Ordering::Relaxed) == 0 {
        ICON_LIVE.store(dot_icon(0x2e, 0xb8, 0x5c).0 as isize, Ordering::Relaxed);
        ICON_MUTED.store(dot_icon(0xe0, 0x3a, 0x3a).0 as isize, Ordering::Relaxed);
    }
    notify(hwnd, NIM_ADD, muted);
}

/// Switches the icon and tooltip to the given state.
pub fn update(hwnd: HWND, muted: bool) {
    notify(hwnd, NIM_MODIFY, muted);
}

pub fn remove(hwnd: HWND) {
    notify(hwnd, NIM_DELETE, false);
}

/// Shows the right-click menu and returns true if the user chose Exit.
pub fn exit_chosen(hwnd: HWND) -> bool {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return false };
        let _ = AppendMenuW(menu, MF_STRING, MENU_EXIT, w!("Exit Mic Toggle"));
        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        // Needed so the menu closes when the user clicks elsewhere.
        let _ = SetForegroundWindow(hwnd);
        let picked = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            cursor.x,
            cursor.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        picked.0 as usize == MENU_EXIT
    }
}

fn notify(hwnd: HWND, action: NOTIFY_ICON_MESSAGE, muted: bool) {
    let icon = if muted { &ICON_MUTED } else { &ICON_LIVE };
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: HICON(icon.load(Ordering::Relaxed) as *mut c_void),
        ..Default::default()
    };
    let tip = if muted { "Microphone: MUTED" } else { "Microphone: live" };
    for (slot, unit) in data.szTip.iter_mut().zip(tip.encode_utf16()) {
        *slot = unit;
    }
    unsafe {
        let _ = Shell_NotifyIconW(action, &data);
    }
}

/// Draws a filled circle of the given colour as a 32x32 icon.
fn dot_icon(r: u8, g: u8, b: u8) -> HICON {
    const N: usize = 32;
    let mut colour = vec![0u8; N * N * 4]; // BGRA
    let mut mask = vec![0xFFu8; N * N / 8]; // 1 = transparent
    let centre = (N as f32 - 1.0) / 2.0;
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = (x as f32 - centre, y as f32 - centre);
            if (dx * dx + dy * dy).sqrt() <= 14.0 {
                let i = (y * N + x) * 4;
                colour[i..i + 4].copy_from_slice(&[b, g, r, 255]);
                mask[y * (N / 8) + x / 8] &= !(0x80u8 >> (x % 8));
            }
        }
    }
    unsafe {
        CreateIcon(None, N as i32, N as i32, 1, 32, mask.as_ptr(), colour.as_ptr())
            .unwrap_or_default()
    }
}
