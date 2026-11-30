use std::collections::VecDeque;

fn count_subarrays(nums: Vec<i32>, k: i64) -> i64 {
    let mut res = 0;
    let mut i = 0;
    let n = nums.len();
    let mut min_queue = VecDeque::new();
    let mut max_queue = VecDeque::new();
    for j in 0..n {
        while min_queue.back().is_some_and(|&i| nums[i] >= nums[j]) {
            min_queue.pop_back();
        }

        min_queue.push_back(j);

        while max_queue.back().is_some_and(|&i| nums[i] <= nums[j]) {
            max_queue.pop_back();
        }

        max_queue.push_back(j);

        loop {
            let a = min_queue[0];
            let b = max_queue[0];
            if (nums[a] as i64 - nums[b] as i64).abs() * (j-i+1) as i64 > k {
                if a == i {
                    min_queue.pop_front();
                }
                if b == i {
                    max_queue.pop_front();
                }

                i += 1;
            } else {
                break;
            }
        }

        res += (j-i+1) as i64;
    }

    res
}

pub fn main() {
    let nums = [1,3,2].to_vec();
    let k = 4;
    println!("{}", count_subarrays(nums, k));
}
