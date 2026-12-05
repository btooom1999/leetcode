fn dominant_index(nums: Vec<i32>) -> i32 {
    let mut nums = nums.into_iter().enumerate().map(|x| (x.1, x.0)).collect::<Vec<_>>();
    nums.sort_unstable();
    let n = nums.len();
    if nums[n-1].0 / 2 >= nums[n-2].0 {
        return nums[n-1].1 as i32;
    }

    -1
}

pub fn main() {
    let nums = [3,6,1,0].to_vec();
    println!("{}", dominant_index(nums));
}
