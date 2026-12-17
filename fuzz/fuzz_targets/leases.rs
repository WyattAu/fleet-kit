//! Fuzz the lease table: arbitrary holder/subject/now sequences must
//! never panic, and table size is bounded by the subject universe.
#![no_main]

use fleet_kit::lease::LeaseTable;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut table = LeaseTable::new();
    let mut now: u64 = 0;
    for byte in data {
        now = now.wrapping_add(*byte as u64);
        let holder = if byte & 1 == 0 { "a" } else { "b" };
        let subject = if byte & 2 == 0 { "estate.yml" } else { "other" };
        match byte & 3 {
            0 | 1 => {
                let _ = table.acquire(subject, holder, now, *byte as u64);
            }
            2 => {
                let _ = table.release(subject, holder);
            }
            _ => {
                let _ = table.held_by(subject, holder, now);
            }
        }
        assert!(table.len() <= 2);
    }
});
