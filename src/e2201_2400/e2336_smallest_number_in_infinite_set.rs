use std::{cmp::Reverse, collections::BinaryHeap};

struct SmallestInfiniteSet {
    heap: BinaryHeap<Reverse<i32>>,
    hashset: [bool; 1001],
}

impl SmallestInfiniteSet {
    fn new() -> Self {
        Self {
            heap: (1..=1000).map(Reverse).collect::<BinaryHeap<_>>(),
            hashset: [true; 1001],
        }
    }

    fn pop_smallest(&mut self) -> i32 {
        let val = self.heap.pop().unwrap().0;
        self.hashset[val as usize] = false;

        val
    }

    fn add_back(&mut self, num: i32) {
        let num = num as usize;
        if !self.hashset[num] {
            self.hashset[num] = true;
            self.heap.push(Reverse(num as i32));
        }
    }
}

pub fn main() {}
