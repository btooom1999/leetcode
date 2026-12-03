use std::collections::BinaryHeap;

#[derive(Debug, PartialEq)]
struct Num(f64);

impl Eq for Num {}

impl Ord for Num {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn halve_array(nums: Vec<i32>) -> i32 {
    let mut sum = 0f64;
    let mut heap = BinaryHeap::new();
    for num in nums {
        heap.push(Num(num as f64));
        sum += num as f64;
    }

    let mut sub = sum;
    let mut ans = 0;
    while sum - sub < sum / 2f64 {
        let num = heap.pop().unwrap().0 / 2f64;
        sub -= num;
        heap.push(Num(num));
        ans += 1;
    }

    ans
}

pub fn main() {
    let nums = [5,19,8,1].to_vec();
    println!("{}", halve_array(nums));
}
