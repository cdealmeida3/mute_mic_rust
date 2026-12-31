//! Mic Toggle: press F13 anywhere in Windows to mute or unmute every microphone.
//!
//! Runs with no window. A tray icon shows the state (green = live, red = muted);
//! left-click it to toggle, right-click it to exit.
#![windows_subsystem = "windows"]

mod audio;
mod tray;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::core::{w, Result};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_NOREPEAT, VK_F13};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, MessageBoxW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetTimer, MB_ICONWARNING, MB_OK, MSG,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_DESTROY, WM_HOTKEY, WM_LBUTTONUP, WM_RBUTTONUP, WM_TIMER,
    WNDCLASSW,
};

const HOTKEY_ID: i32 = 1;
const TIMER_ID: usize = 1;
/// How often to check whether something else changed the mute state.
const REFRESH_MS: u32 = 2000;

static MUTED: AtomicBool = AtomicBool::new(false);
static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

fn main() {
    let _ = run();
}

fn run() -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let hinstance: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = w!("MicToggleWindow");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassW(&wc);
        // A normal window that is never shown: it only receives hotkey, timer and tray messages.
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!("Mic Toggle"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            hinstance,
            None,
        )?;

        if RegisterHotKey(hwnd, HOTKEY_ID, MOD_NOREPEAT, VK_F13.0 as u32).is_err() {
            MessageBoxW(
                None,
                w!("F13 is already taken. Mic Toggle is probably running already."),
                w!("Mic Toggle"),
                MB_OK | MB_ICONWARNING,
            );
            return Ok(());
        }

        WM_TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        MUTED.store(audio::is_muted().unwrap_or(false), Ordering::Relaxed);
        tray::add(hwnd, MUTED.load(Ordering::Relaxed));
        SetTimer(hwnd, TIMER_ID, REFRESH_MS, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => toggle(hwnd),
        WM_TIMER => {
            // Picks up mute changes made elsewhere (Windows settings, other apps).
            if let Ok(now) = audio::is_muted() {
                if MUTED.swap(now, Ordering::Relaxed) != now {
                    tray::update(hwnd, now);
                }
            }
        }
        tray::WM_TRAY => match lp.0 as u32 {
            WM_LBUTTONUP => toggle(hwnd),
            WM_RBUTTONUP => {
                if tray::exit_chosen(hwnd) {
                    let _ = DestroyWindow(hwnd);
                }
            }
            _ => {}
        },
        WM_DESTROY => {
            tray::remove(hwnd);
            PostQuitMessage(0);
        }
        // Explorer restarted: the tray icon has to be added again.
        m if m != 0 && m == WM_TASKBAR_CREATED.load(Ordering::Relaxed) => {
            tray::add(hwnd, MUTED.load(Ordering::Relaxed));
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

fn toggle(hwnd: HWND) {
    let mute = !audio::is_muted().unwrap_or(MUTED.load(Ordering::Relaxed));
    if audio::set_muted(mute).is_ok() {
        MUTED.store(mute, Ordering::Relaxed);
        tray::update(hwnd, mute);
    }
}
