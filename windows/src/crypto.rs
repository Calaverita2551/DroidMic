//! Descifrado del audio con AES-256-GCM (también verifica que nadie lo cambió).
//!
//! Paquete: "DMA3" (48 kHz) o "DMA1" (16 kHz); "DMM3"/"DMM1" piden además oírse en la PC · sesión (u64) · secuencia (u32) · audio cifrado · etiqueta (16).
//! Aviso al teléfono: "DMK3" · sesión con el bit alto · secuencia · etiqueta (16).

use crate::auth::{derive_key, Gate};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};

const HEADER: usize = 16;

pub struct Decryptor {
    cipher: Aes256Gcm,
    gate: Gate,
    /// Sesión y secuencia del último paquete aceptado.
    last: Option<(u64, u32)>,
    /// Última muestra de 16 kHz, para unir un paquete con el siguiente.
    previous: i16,
    /// El teléfono pide escuchar su voz en los audífonos de la PC.
    mirror: bool,
}

impl Decryptor {
    pub fn new(code: &str) -> Self {
        let key = derive_key(code.as_bytes());
        Self {
            cipher: Aes256Gcm::new(&key.into()),
            gate: Gate::default(),
            last: None,
            previous: 0,
            mirror: false,
        }
    }

    /// Devuelve el audio si el código coincide y el paquete es nuevo.
    pub fn open(&mut self, packet: &[u8]) -> Option<Vec<u8>> {
        if packet.len() <= HEADER + 16
            || !matches!(&packet[..4], b"DMA3" | b"DMA1" | b"DMM3" | b"DMM1")
        {
            return None;
        }
        let payload = Payload {
            msg: &packet[HEADER..],
            aad: &packet[..HEADER],
        };
        // Sesión + secuencia forman el número único de cada paquete.
        let audio = self
            .cipher
            .decrypt(Nonce::from_slice(&packet[4..HEADER]), payload)
            .ok()?;
        let session = u64::from_le_bytes(packet[4..12].try_into().ok()?);
        let sequence = u32::from_le_bytes(packet[12..16].try_into().ok()?);
        if !self.gate.accept(session, sequence) {
            return None;
        }
        self.last = Some((session, sequence));
        // Va dentro de los datos autenticados: nadie puede activarlo sin la clave.
        self.mirror = packet[2] == b'M';
        if packet[3] == b'1' {
            return Some(self.upsample(&audio));
        }
        Some(audio)
    }

    pub fn mirror(&self) -> bool {
        self.mirror
    }

    /// Convierte 16 kHz a 48 kHz: tres muestras por cada una, interpoladas.
    fn upsample(&mut self, audio: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(audio.len() * 3);
        for pair in audio.chunks_exact(2) {
            let next = i16::from_le_bytes([pair[0], pair[1]]);
            let from = i32::from(self.previous);
            let step = i32::from(next) - from;
            for i in 1..=3 {
                out.extend_from_slice(&((from + step * i / 3) as i16).to_le_bytes());
            }
            self.previous = next;
        }
        out
    }

    /// Confirmación firmada de que llegó audio, para que el teléfono lo muestre.
    pub fn ack(&self) -> Option<Vec<u8>> {
        let (session, sequence) = self.last?;
        let mut reply = b"DMK3".to_vec();
        // El bit alto evita repetir un número único que ya usó el audio.
        reply.extend_from_slice(&(session | 1 << 63).to_le_bytes());
        reply.extend_from_slice(&sequence.to_le_bytes());
        let payload = Payload {
            msg: &[],
            aad: &reply,
        };
        let tag = self
            .cipher
            .encrypt(Nonce::from_slice(&reply[4..HEADER]), payload)
            .ok()?;
        reply.extend_from_slice(&tag);
        Some(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paquete cifrado con las mismas funciones de Java que usa Android.
    #[test]
    fn opens_android_packet() {
        let hex = "444d4133e8030000000000000500000067351cd0b804d21e66c19cf65b0a18ac78cd05fe";
        let packet: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        assert!(Decryptor::new("ZZZZ9999").open(&packet).is_none());
        let mut right = Decryptor::new("ABCD2345");
        assert_eq!(right.open(&packet), Some(vec![1, 2, 3, 4]));
        assert_eq!(right.open(&packet), None);
        let ack = right.ack().unwrap();
        assert_eq!(ack.len(), 32);
        assert_eq!(&ack[..4], b"DMK3");
    }

    #[test]
    fn upsamples_three_times() {
        let mut d = Decryptor::new("ABCD2345");
        let out = d.upsample(&300i16.to_le_bytes());
        let samples: Vec<i16> = out
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        assert_eq!(samples, [100, 200, 300]);
    }
}
