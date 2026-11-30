fn max_product(mut nums: Vec<i32>) -> i32 {
    nums.sort_unstable();
    let n = nums.len();
    (nums[n-1]-1) * (nums[n-2]-1)
}

pub fn main() {}
