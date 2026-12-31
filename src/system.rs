//! Volume dan media di thread terpisah supaya UI tidak pernah terblokir.
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use windows::core::Result;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
use windows::Win32::Media::Audio::{Endpoints::IAudioEndpointVolume, *};
use windows::Win32::System::Com::*;

pub enum Command {
    Volume(f32),
    Previous,
    PlayPause,
    Next,
}

#[derive(Default, Clone)]
pub struct Status {
    pub volume: Option<u8>,
    pub title: String,
}

fn endpoint() -> Result<IAudioEndpointVolume> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        e.GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)
    }
}

pub fn spawn() -> (mpsc::Sender<Command>, Arc<Mutex<Status>>) {
    let (tx, rx) = mpsc::channel();
    let status = Arc::new(Mutex::new(Status::default()));
    let out = status.clone();
    std::thread::spawn(move || {
        // SAFETY: inisialisasi COM sekali untuk thread ini.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let manager = Manager::RequestAsync().and_then(|op| op.join()).ok();
        loop {
            let command = match rx.recv_timeout(Duration::from_millis(400)) {
                Ok(c) => Some(c),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => return,
            };
            // Diambil ulang agar mengikuti pergantian perangkat audio.
            let audio = endpoint().ok();
            let session = manager.as_ref().and_then(|m| m.GetCurrentSession().ok());
            match (command, &audio, &session) {
                (Some(Command::Volume(d)), Some(a), _) => unsafe {
                    if let Ok(v) = a.GetMasterVolumeLevelScalar() {
                        let _ =
                            a.SetMasterVolumeLevelScalar((v + d).clamp(0.0, 1.0), std::ptr::null());
                    }
                },
                (Some(Command::Previous), _, Some(s)) => drop(s.TrySkipPreviousAsync()),
                (Some(Command::PlayPause), _, Some(s)) => drop(s.TryTogglePlayPauseAsync()),
                (Some(Command::Next), _, Some(s)) => drop(s.TrySkipNextAsync()),
                _ => {}
            }
            let volume = audio.and_then(|a| unsafe { a.GetMasterVolumeLevelScalar().ok() });
            let title = session
                .and_then(|s| {
                    s.TryGetMediaPropertiesAsync()
                        .ok()?
                        .join()
                        .ok()?
                        .Title()
                        .ok()
                })
                .map(|t| t.to_string())
                .unwrap_or_default();
            if let Ok(mut st) = out.lock() {
                *st = Status {
                    volume: volume.map(|v| (v * 100.0).round() as u8),
                    title,
                };
            }
        }
    });
    (tx, status)
}
