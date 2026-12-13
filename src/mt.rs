//! Mersenne Twister MT19937, idêntico ao MTRand (Richard Wagner) usado pelo Structure Synth,
//! para que a mesma semente gere as mesmas escolhas aleatórias.

const N: usize = 624;
const M: usize = 397;

#[derive(Clone)]
pub struct Mt {
    state: [u32; N],
    idx: usize,
}

impl Mt {
    pub fn new(seed: u32) -> Mt {
        let mut m = Mt {
            state: [0; N],
            idx: N,
        };
        m.seed(seed);
        m
    }

    pub fn seed(&mut self, seed: u32) {
        self.state[0] = seed;
        for i in 1..N {
            let prev = self.state[i - 1];
            self.state[i] = 1812433253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        self.idx = N;
    }

    fn reload(&mut self) {
        let s = &mut self.state;
        for i in 0..N {
            let y = (s[i] & 0x8000_0000) | (s[(i + 1) % N] & 0x7fff_ffff);
            let mut v = s[(i + M) % N] ^ (y >> 1);
            if s[(i + 1) % N] & 1 != 0 {
                v ^= 0x9908_b0df;
            }
            s[i] = v;
        }
        self.idx = 0;
    }

    /// Inteiro em [0, 2^32-1].
    pub fn next_u32(&mut self) -> u32 {
        if self.idx >= N {
            self.reload();
        }
        let mut y = self.state[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// Real em [0,1] (fechado), como MTRand::rand().
    pub fn rand(&mut self) -> f64 {
        self.next_u32() as f64 * (1.0 / 4294967295.0)
    }

    /// Inteiro em [0,n], como MTRand::randInt(n).
    pub fn rand_int(&mut self, n: u32) -> u32 {
        let mut used = n;
        used |= used >> 1;
        used |= used >> 2;
        used |= used >> 4;
        used |= used >> 8;
        used |= used >> 16;
        loop {
            let i = self.next_u32() & used;
            if i <= n {
                return i;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn referencia_mt19937() {
        // Saída de referência do mt19937 com semente 5489.
        let mut m = Mt::new(5489);
        assert_eq!(m.next_u32(), 3499211612);
        assert_eq!(m.next_u32(), 581869302);
        assert_eq!(m.next_u32(), 3890346734);
    }
}
