pub struct SplitMix64 {
    pub state: u64,
}

impl SplitMix64 {
    pub fn new(state: u64) -> Self {
        SplitMix64 { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below_u64(&mut self, upper_bound: u64) -> u64 {
        let mut m = (self.next_u64() as u128) * (upper_bound as u128);
        if (m as u64) < upper_bound {
            let t = upper_bound.wrapping_neg() % upper_bound;
            while (m as u64) < t {
                m = (self.next_u64() as u128) * (upper_bound as u128);
            }
        }
        (m >> 64) as u64
    }

    pub fn below_u32(&mut self, upper_bound: u32) -> u32 {
        let mut m = (self.next_u64() as u32 as u64) * (upper_bound as u64);
        if (m as u32) < upper_bound {
            let t = upper_bound.wrapping_neg() % upper_bound;
            while (m as u32) < t {
                m = (self.next_u64() as u32 as u64) * (upper_bound as u64);
            }
        }
        (m >> 32) as u32
    }

    pub fn below(&mut self, upper_bound: usize) -> usize {
        assert!(upper_bound > 0, "empty range");
        self.below_u64(upper_bound as u64) as usize
    }

    pub fn in_closed(&mut self, lower: usize, upper: usize) -> usize {
        lower + self.below(upper - lower + 1)
    }

    pub fn byte(&mut self) -> u8 {
        self.next_u64() as u8
    }

    pub fn u32_through(&mut self, upper: u32) -> u32 {
        match upper.checked_add(1) {
            Some(bound) => self.below_u32(bound),
            None => self.next_u64() as u32,
        }
    }
}
