use std::{cmp::Reverse, collections::BinaryHeap};

fn min_operations(nums: Vec<i32>, k: i32) -> i32 {
    let mut heap = nums.into_iter().map(Reverse).collect::<BinaryHeap<_>>();
    let mut ans = 0;
    while heap.len() > 1 {
        let x = heap.pop().unwrap().0;
        let y = heap.pop().unwrap().0;
        if x >= k {
            break;
        }

        heap.push(Reverse(x.min(y).saturating_mul(2).saturating_add(x.max(y))));
        ans += 1;
    }

    ans
}

pub fn main() {
    let nums = [2,11,10,1,3].to_vec();
    let k = 10;
    println!("{}", min_operations(nums, k));
}
