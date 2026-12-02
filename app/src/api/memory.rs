// The PC's memory (play-a-profile.md, Profile page, Memory). The PC's own figures are in bytes.

use sysinfo::{MemoryRefreshKind, System};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PcMemory {
    pub total: u64,
    pub used: u64,
}

impl PcMemory {
    pub fn read() -> PcMemory {
        let mut system = System::new();
        // The RAM only: the swap is not memory a game can count on.
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        PcMemory { total: system.total_memory(), used: system.used_memory() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_pc() {
        let pc = PcMemory::read();
        assert!(pc.total > 0);
        assert!(pc.used <= pc.total);
    }
}
