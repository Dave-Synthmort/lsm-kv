use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::memtable::Entry;

/// K-way merge of sorted runs. Newer runs (lower index) shadow older ones.
/// Tombstones are dropped only when merging into the bottom level.
pub fn merge(runs: Vec<Vec<Entry>>, bottom: bool) -> Vec<Entry> {
    let mut heap = BinaryHeap::new();
    for (age, run) in runs.iter().enumerate() {
        if let Some((k, _)) = run.first() {
            heap.push(Reverse((k.clone(), age, 0usize)));
        }
    }
    let mut out: Vec<Entry> = Vec::new();
    while let Some(Reverse((k, age, i))) = heap.pop() {
        let v = runs[age][i].1.clone();
        if out.last().map_or(true, |(lk, _)| *lk != k) && !(bottom && v.is_none()) {
            out.push((k, v));
        }
        if i + 1 < runs[age].len() {
            heap.push(Reverse((runs[age][i + 1].0.clone(), age, i + 1)));
        }
    }
    out
}
