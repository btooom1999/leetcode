use std::{cmp::Reverse, collections::BinaryHeap};

fn minimize_string_value(s: String) -> String {
    let mut s = s.into_bytes();
    let mut counts = [0; 26];

    for &b in &s {
        if b != b'?' {
            counts[(b - b'a') as usize] += 1;
        }
    }

    let mut counts = counts.into_iter().enumerate().map(|v| Reverse((v.1, v.0))).collect::<BinaryHeap<_>>();
    let mut heap = BinaryHeap::new();
    for &b in &s {
        if b == b'?' {
            let (count, i) = counts.pop().unwrap().0;
            heap.push(Reverse(i as u8));
            counts.push(Reverse((count+1, i)));
        }
    }

    for b in s.iter_mut() {
        if *b == b'?' {
            *b = heap.pop().unwrap().0 + b'a';
        }
    }

    String::from_utf8(s).unwrap()
}

pub fn main() {
    let s = "a?a?".to_string();
    println!("{}", minimize_string_value(s));
}
