//! Microphone mute control through the Windows Core Audio API.

use windows::core::Result;
use windows::Win32::Foundation::BOOL;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

/// Whether the default recording device is muted.
pub fn is_muted() -> Result<bool> {
    unsafe {
        let device = enumerator()?.GetDefaultAudioEndpoint(eCapture, eConsole)?;
        let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        Ok(volume.GetMute()?.as_bool())
    }
}

/// Mutes or unmutes every active recording device, so it does not matter which
/// microphone an app has picked.
pub fn set_muted(mute: bool) -> Result<()> {
    unsafe {
        let devices = enumerator()?.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for i in 0..devices.GetCount()? {
            let volume: Result<IAudioEndpointVolume> = devices.Item(i)?.Activate(CLSCTX_ALL, None);
            if let Ok(volume) = volume {
                let _ = volume.SetMute(BOOL::from(mute), std::ptr::null());
            }
        }
    }
    Ok(())
}
