use std::collections::HashMap;

fn max_subsequence(nums: Vec<i32>, k: i32) -> Vec<i32> {
    let mut sorted_nums = nums.clone();
    sorted_nums.sort_unstable();

    let k = k as usize;
    let n = nums.len();
    let mut hashmap = HashMap::<_, i32>::new();
    for i in n-k..n {
        *hashmap.entry(sorted_nums[i]).or_default() += 1;
    }

    let mut res = vec![];
    for i in 0..n {
        if let Some(count) = hashmap.get_mut(&nums[i]) {
            res.push(nums[i]);
            if *count > 1 {
                *count -= 1;
            } else {
                hashmap.remove(&nums[i]);
            }
        }
    }

    res
}

pub fn main() {
    let nums = [2,1,3,3].to_vec();
    let k = 2;
    println!("{:?}", max_subsequence(nums, k));
}
