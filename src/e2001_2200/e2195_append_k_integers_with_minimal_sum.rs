fn minimal_k_sum(mut nums: Vec<i32>, mut k: i32) -> i64 {
    nums.sort_unstable();
    nums.push(i32::MAX);

    let n = nums.len();
    let mut i = 0;
    let mut res = 0;
    while i < n && k > 0 {
        let prev_num = if i == 0 { 0 } else { nums[i-1] };
        let count = (nums[i] - prev_num - 1).max(0).min(k);
        res += prev_num as i64 * count as i64;
        res += count as i64 * (count+1) as i64 / 2;
        k -= count;
        i += 1;
    }

    res
}

pub fn main() {
    let nums = [96,44,99,25,61,84,88,18,19,33,60,86,52,19,32,47,35,50,94,17,29,98,22,21,72,100,40,84].to_vec();
    let k = 35;
    println!("{}", minimal_k_sum(nums, k));
}
