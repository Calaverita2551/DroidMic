//! Derivación de la clave a partir del código y control de paquetes repetidos.

const ROUNDS: u32 = 100_000;
const SALT: &[u8] = b"DroidMic-v3";

/// PBKDF2-HMAC-SHA256: lento a propósito para que cueste adivinar el código.
pub fn derive_key(code: &[u8]) -> [u8; 32] {
    let mut block = hmac(code, &[SALT, &1u32.to_be_bytes()]);
    let mut key = block;
    for _ in 1..ROUNDS {
        block = hmac(code, &[&block]);
        for (k, b) in key.iter_mut().zip(block) {
            *k ^= b;
        }
    }
    key
}

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (total, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *total = total.wrapping_add(v);
        }
    }
    let mut out = [0u8; 32];
    for (chunk, v) in out.chunks_exact_mut(4).zip(h) {
        chunk.copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// HMAC con clave de hasta 64 bytes (el código usa 8).
fn hmac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut inner = vec![0x36u8; 64];
    let mut outer = vec![0x5cu8; 64];
    for (i, k) in key.iter().take(64).enumerate() {
        inner[i] ^= k;
        outer[i] ^= k;
    }
    for part in parts {
        inner.extend_from_slice(part);
    }
    outer.extend_from_slice(&sha256(&inner));
    sha256(&outer)
}

/// Recuerda lo último aceptado para rechazar paquetes repetidos.
#[derive(Default)]
pub struct Gate {
    session: u64,
    sequence: u32,
}

impl Gate {
    /// `true` si el paquete es más nuevo que el último aceptado.
    pub fn accept(&mut self, session: u64, sequence: u32) -> bool {
        if session < self.session || (session == self.session && sequence <= self.sequence) {
            return false;
        }
        self.session = session;
        self.sequence = sequence;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn known_vectors() {
        assert_eq!(
            sha256(b"abc").to_vec(),
            hex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert_eq!(
            sha256(&[b'a'; 200]).to_vec(),
            hex("c2a908d98f5df987ade41b5fce213067efbcc21ef2240212a41e54b5e7c28ae5")
        );
        assert_eq!(
            hmac(b"Jefe", &[b"what do ya want for nothing?"]).to_vec(),
            hex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")
        );
    }

    #[test]
    fn derives_same_key_as_android() {
        assert_eq!(
            derive_key(b"ABCD2345").to_vec(),
            hex("4e5b384572372c443e447a77966f7e93f6637686522ad2673f6257c266e2da97")
        );
    }

    #[test]
    fn rejects_repeated_packets() {
        let mut gate = Gate::default();
        assert!(gate.accept(1000, 1));
        assert!(!gate.accept(1000, 1));
        assert!(gate.accept(1000, 2));
        assert!(!gate.accept(999, 50));
        assert!(gate.accept(1001, 1));
    }
}
