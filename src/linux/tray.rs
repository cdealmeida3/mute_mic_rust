//! Tray indicator: a green microphone while live, a red struck-through one while muted.
//! Uses the StatusNotifierItem protocol (KDE, and GNOME with the AppIndicator extension).

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip};

use super::audio;

struct MicTray {
    muted: bool,
    live_icon: Icon,
    muted_icon: Icon,
}

impl MicTray {
    fn toggle(&mut self) {
        if let Ok(muted) = audio::toggle() {
            self.muted = muted;
        }
    }

    fn label(&self) -> &'static str {
        if self.muted { "Microphone: MUTED" } else { "Microphone: live" }
    }
}

impl ksni::Tray for MicTray {
    fn id(&self) -> String {
        "mic-toggle".into()
    }

    fn title(&self) -> String {
        self.label().into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![if self.muted { self.muted_icon.clone() } else { self.live_icon.clone() }]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: self.label().into(), ..Default::default() }
    }

    // Left click where the panel passes it on; GNOME sends a middle click here.
    fn activate(&mut self, _x: i32, _y: i32) {
        self.toggle();
    }

    fn secondary_activate(&mut self, _x: i32, _y: i32) {
        self.toggle();
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: if self.muted { "Unmute microphone" } else { "Mute microphone" }.into(),
                activate: Box::new(|tray: &mut Self| tray.toggle()),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Exit Mic Toggle".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub struct TrayHandle(Handle<MicTray>);

impl TrayHandle {
    /// Switches the icon and tooltip to the given state.
    pub fn set(&self, muted: bool) {
        self.0.update(|tray| tray.muted = muted);
    }
}

pub fn spawn(muted: bool) -> Result<TrayHandle, ksni::Error> {
    let tray = MicTray {
        muted,
        live_icon: mic_icon([0x2e, 0xb8, 0x5c], false),
        muted_icon: mic_icon([0xe0, 0x3a, 0x3a], true),
    };
    tray.spawn().map(TrayHandle)
}

/// Draws a microphone in the given colour as a 64x64 icon, struck through when `slash` is set.
fn mic_icon(rgb: [u8; 3], slash: bool) -> Icon {
    const N: i32 = 64;
    const SUB: i32 = 4; // samples per pixel side, for smooth edges

    // 0 = empty, 1 = drawn.
    let sample = |x: f32, y: f32| -> bool {
        if slash {
            // Distance to the diagonal from bottom-left to top-right.
            let d = (x + y - 64.0).abs() / std::f32::consts::SQRT_2;
            let along = (x - y).abs() / std::f32::consts::SQRT_2;
            if along <= 30.0 {
                if d <= 2.8 {
                    return true;
                }
                if d <= 6.0 {
                    return false; // clear gap either side of the stroke
                }
            }
        }
        let dx = (x - 32.0).abs();
        // Capsule: the microphone body.
        let cy = y.clamp(15.0, 31.0);
        if (dx * dx + (y - cy) * (y - cy)).sqrt() <= 9.0 {
            return true;
        }
        // Cradle: a half ring under the body.
        let r = (dx * dx + (y - 31.0) * (y - 31.0)).sqrt();
        if (y >= 31.0 && (14.5..=18.5).contains(&r)) || ((25.0..31.0).contains(&y) && (14.5..=18.5).contains(&dx)) {
            return true;
        }
        // Stem and foot.
        (dx <= 2.0 && (49.0..=56.0).contains(&y)) || (dx <= 10.0 && (54.0..=58.0).contains(&y))
    };

    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for py in 0..N {
        for px in 0..N {
            let mut hits = 0;
            for sy in 0..SUB {
                for sx in 0..SUB {
                    let x = px as f32 + (sx as f32 + 0.5) / SUB as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SUB as f32;
                    hits += sample(x, y) as i32;
                }
            }
            let alpha = (hits * 255 / (SUB * SUB)) as u8;
            data.extend_from_slice(&[alpha, rgb[0], rgb[1], rgb[2]]); // ARGB
        }
    }
    Icon { width: N, height: N, data }
}
