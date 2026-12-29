//! Sonidos cortos al iniciar y detener.

use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

pub fn play(connected: bool) {
    let wav: &'static [u8] = if connected {
        include_bytes!("../assets/connect.wav")
    } else {
        include_bytes!("../assets/disconnect.wav")
    };
    // Con SND_MEMORY el "nombre" es en realidad el contenido del WAV.
    unsafe {
        PlaySoundW(
            wav.as_ptr().cast(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}
