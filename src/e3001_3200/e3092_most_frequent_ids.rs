use std::collections::{BinaryHeap, HashMap};

fn most_frequent_i_ds(nums: Vec<i32>, freq: Vec<i32>) -> Vec<i64> {
    let mut hashmap = HashMap::<_, i64>::new();
    let mut res = vec![];
    let mut heap = BinaryHeap::new();

    for i in 0..nums.len() {
        let val = hashmap.entry(nums[i]).or_default();
        *val += freq[i] as i64;
        heap.push((*val, nums[i]));

        while heap.peek().is_some_and(|v| *hashmap.get(&v.1).unwrap() != v.0) {
            heap.pop();
        }

        res.push(heap.peek().unwrap().0);
    }

    res
}

pub fn main() {
    let nums = [2,3,2,1].to_vec();
    let freq = [3,2,-3,1].to_vec();
    println!("{:?}", most_frequent_i_ds(nums, freq));
}
