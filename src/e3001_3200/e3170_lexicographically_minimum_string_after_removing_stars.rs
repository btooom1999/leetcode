use std::{cmp::Reverse, collections::BinaryHeap};

fn clear_stars(s: String) -> String {
    let mut heap = BinaryHeap::new();
    for (i, c) in s.chars().enumerate() {
        if c != '*' {
            heap.push((Reverse(c), i));
        } else {
            heap.pop();
        }
    }

    let mut heap = heap.into_iter().collect::<Vec<_>>();
    heap.sort_unstable_by_key(|a| a.1);
    heap.into_iter().map(|v| v.0.0).collect()
}

pub fn main() {
    let s = "aaba*".to_string();
    println!("{}", clear_stars(s));
}
