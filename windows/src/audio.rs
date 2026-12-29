//! Cola de audio con retraso limitado y conversión de frecuencia.

use std::collections::VecDeque;

/// Frecuencia a la que transmite el teléfono.
pub const INPUT_RATE: u32 = 48_000;
/// Colchón que se junta antes de sonar, para aguantar irregularidades del Wi-Fi.
const TARGET: usize = INPUT_RATE as usize * 60 / 1000;
/// Si se acumula más que esto, se descarta lo viejo.
const MAX: usize = INPUT_RATE as usize * 200 / 1000;

pub struct AudioQueue {
    samples: VecDeque<i16>,
    /// Muestras de entrada que se avanzan por cada muestra de salida.
    step: f64,
    /// Posición (0 a 1) entre la primera y la segunda muestra.
    pos: f64,
    playing: bool,
}

impl AudioQueue {
    pub fn new(output_rate: u32) -> Self {
        Self {
            samples: VecDeque::with_capacity(MAX * 2),
            step: f64::from(INPUT_RATE) / f64::from(output_rate),
            pos: 0.0,
            playing: false,
        }
    }

    pub fn push(&mut self, new: impl Iterator<Item = i16>) {
        self.samples.extend(new);
        if self.samples.len() > MAX {
            let excess = self.samples.len() - TARGET;
            self.samples.drain(..excess);
        }
    }

    /// Siguiente muestra a la frecuencia del dispositivo (interpolación lineal).
    pub fn next_sample(&mut self) -> i16 {
        if !self.playing {
            if self.samples.len() < TARGET {
                return 0;
            }
            self.playing = true;
        }
        if self.samples.len() < 2 {
            // Se vació: volver a juntar colchón.
            self.playing = false;
            self.pos = 0.0;
            return 0;
        }
        let a = f64::from(self.samples[0]);
        let b = f64::from(self.samples[1]);
        let value = a + (b - a) * self.pos;
        self.pos += self.step;
        while self.pos >= 1.0 && !self.samples.is_empty() {
            self.samples.pop_front();
            self.pos -= 1.0;
        }
        value.round() as i16
    }

    /// Audio en espera, en milisegundos.
    pub fn delay_ms(&self) -> u64 {
        self.samples.len() as u64 * 1000 / u64::from(INPUT_RATE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_cushion() {
        let mut q = AudioQueue::new(48_000);
        q.push(std::iter::repeat(100).take(TARGET - 1));
        assert_eq!(q.next_sample(), 0);
        q.push(std::iter::once(100));
        assert_eq!(q.next_sample(), 100);
    }

    #[test]
    fn delay_is_bounded() {
        let mut q = AudioQueue::new(48_000);
        for _ in 0..500 {
            q.push(std::iter::repeat(1).take(960));
            assert!(q.delay_ms() <= 200);
        }
    }

    #[test]
    fn converts_rate() {
        for rate in [44_100u32, 48_000, 96_000] {
            let mut q = AudioQueue::new(rate);
            let (mut out, mut sent) = (0usize, 0usize);
            // 10 s: entra un paquete de 20 ms y sale lo de 20 ms.
            q.push(std::iter::repeat(500).take(TARGET));
            for _ in 0..500 {
                q.push(std::iter::repeat(500).take(960));
                sent += 960;
                for _ in 0..rate / 50 {
                    assert_eq!(q.next_sample(), 500, "corte a {rate} Hz");
                    out += 1;
                }
            }
            assert_eq!(out, rate as usize * 10);
            assert_eq!(sent, 480_000);
            assert!((59..=61).contains(&q.delay_ms()), "{}", q.delay_ms());
        }
    }

    #[test]
    fn recovers_after_underrun() {
        let mut q = AudioQueue::new(44_100);
        q.push(std::iter::repeat(7).take(TARGET));
        for _ in 0..10_000 {
            q.next_sample();
        }
        assert_eq!(q.next_sample(), 0);
        q.push(std::iter::repeat(7).take(TARGET));
        assert_eq!(q.next_sample(), 7);
    }
}
