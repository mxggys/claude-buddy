//! Mikrofon → Mund (wie `setMic`/`updateMic` in Electron): misst über WASAPI nur die Lautstärke (RMS) der
//! Standard-Aufnahme. Nichts wird gespeichert, abgespielt oder verschickt. Läuft in einem eigenen Thread,
//! solange der Schalter an ist.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
    eCapture, eConsole,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};

static ON: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
static LEVEL: AtomicU32 = AtomicU32::new(0);

/// an- oder ausschalten
pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
    if !on {
        LEVEL.store(0, Ordering::Relaxed);
        return;
    }
    if !RUNNING.swap(true, Ordering::AcqRel) {
        std::thread::spawn(|| {
            if let Err(e) = capture() {
                crate::log::line(&format!("mikrofon: {e}"));
            }
            LEVEL.store(0, Ordering::Relaxed);
            RUNNING.store(false, Ordering::Release);
        });
    }
}

/// letzte gemessene Lautstärke (0…1)
pub fn level() -> f64 {
    f32::from_bits(LEVEL.load(Ordering::Relaxed)) as f64
}

#[derive(Clone, Copy)]
enum Sample {
    F32,
    I16,
    I32,
}

fn capture() -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let result = (|| {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = devices.GetDefaultAudioEndpoint(eCapture, eConsole)?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let fmt = client.GetMixFormat()?;
            let f: WAVEFORMATEX = *fmt;
            let tag = if f.wFormatTag as u32 == 0xFFFE { (*(fmt as *const WAVEFORMATEXTENSIBLE)).SubFormat.data1 } else { f.wFormatTag as u32 };
            let sample = match (tag, f.wBitsPerSample) {
                (3, 32) => Sample::F32,
                (1, 16) => Sample::I16,
                (1, 32) => Sample::I32,
                _ => Sample::F32,
            };
            let channels = f.nChannels.max(1) as usize;
            // halbe Sekunde Puffer, nur messen
            let r = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 5_000_000, 0, fmt, None);
            CoTaskMemFree(Some(fmt as *const _));
            r?;
            let cap: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            while ON.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(40));
                let mut sum = 0.0f64;
                let mut n = 0usize;
                while cap.GetNextPacketSize()? > 0 {
                    let mut data = std::ptr::null_mut();
                    let (mut frames, mut flags) = (0u32, 0u32);
                    cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                    let count = frames as usize * channels;
                    // Bit 2 = Stille
                    if flags & 2 == 0 && !data.is_null() {
                        match sample {
                            Sample::F32 => {
                                for v in std::slice::from_raw_parts(data as *const f32, count) {
                                    sum += (*v as f64) * (*v as f64);
                                }
                            }
                            Sample::I16 => {
                                for v in std::slice::from_raw_parts(data as *const i16, count) {
                                    let x = *v as f64 / 32768.0;
                                    sum += x * x;
                                }
                            }
                            Sample::I32 => {
                                for v in std::slice::from_raw_parts(data as *const i32, count) {
                                    let x = *v as f64 / 2147483648.0;
                                    sum += x * x;
                                }
                            }
                        }
                    }
                    n += count;
                    cap.ReleaseBuffer(frames)?;
                }
                if n > 0 {
                    LEVEL.store(((sum / n as f64).sqrt() as f32).to_bits(), Ordering::Relaxed);
                }
            }
            client.Stop()?;
            Ok(())
        })();
        CoUninitialize();
        result
    }
}
