fn sort_array_by_parity_ii(nums: Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut odd = 1;
    let mut even = 0;
    let mut res = vec![-1; n];
    for i in 0..n {
        if nums[i] % 2 == 0 {
            res[even] = nums[i];
            even += 2;
        } else {
            res[odd] = nums[i];
            odd += 2;
        }
    }

    res
}

pub fn main() {
    let nums = [4,2,5,7].to_vec();
    println!("{:?}", sort_array_by_parity_ii(nums));
}
