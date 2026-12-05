fn largest_sum_after_k_negations(mut nums: Vec<i32>, mut k: i32) -> i32 {
    nums.sort_unstable();
    let mut sum = 0;
    let mut min = i32::MAX;
    for num in nums {
        if k>0 && num<0 {
            k -= 1;
            sum += num.abs();
            min = min.min(num.abs());
        } else {
            sum += num;
            min = min.min(num);
        }
    }

    if k>0 && k%2 != 0 {
        sum -= min;
        sum += -min;
    }

    sum
}

pub fn main() {
    let nums = [4,2,3].to_vec();
    let k = 1;
    println!("{}", largest_sum_after_k_negations(nums, k));
}
