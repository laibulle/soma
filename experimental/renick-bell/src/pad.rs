use crate::harmonic_map::ChordMap;

pub struct PadAgent {
    chord_map: ChordMap,
}

impl PadAgent {
    pub fn new(chord_map: ChordMap) -> Self {
        Self { chord_map }
    }

    pub fn get_current_root(&self, time: f64) -> f64 {
        self.chord_map.get_current_root(time)
    }
}
