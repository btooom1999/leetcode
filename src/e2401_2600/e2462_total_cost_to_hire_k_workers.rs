use std::{cmp::Reverse, collections::BinaryHeap};

fn total_cost(costs: Vec<i32>, k: i32, candidates: i32) -> i64 {
    let n = costs.len();
    let candidates = candidates as usize;

    let mut left_heap = BinaryHeap::new();
    for i in 0..candidates {
        left_heap.push(Reverse(costs[i]));
    }

    let mut right_heap = BinaryHeap::new();
    for i in (n-candidates).max(candidates)..n {
        right_heap.push(Reverse(costs[i]));
    }

    let mut i = candidates-1;
    let mut j = (n-candidates).max(candidates);

    let mut res = 0;
    for _ in 0..k {
        if left_heap.peek().is_some_and(|&Reverse(v)| v <= right_heap.peek().unwrap_or(&Reverse(i32::MAX)).0) {
            res += left_heap.pop().unwrap().0 as i64;
            if i+1 < j {
                i += 1;
                left_heap.push(Reverse(costs[i]));
            }
        } else {
            res += right_heap.pop().unwrap_or(Reverse(0)).0 as i64;
            if i+1 < j {
                j -= 1;
                right_heap.push(Reverse(costs[j]));
            }
        }
    }

    res
}

pub fn main() {
    let costs = [17,12,10,2,7,2,11,20,8].to_vec();
    let k = 3;
    let candidates = 4;
    println!("{}", total_cost(costs, k, candidates));
}
