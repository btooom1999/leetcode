fn minimum_operations(mut nums: Vec<i32>) -> i32 {
    nums.sort_unstable();
    let mut extra = 0;
    let mut res = 0;
    for num in nums {
        if num - extra <= 0 {
            continue;
        }

        extra += num - extra;
        res += 1;
    }

    res
}

pub fn main() {
    let nums = [1,5,0,3,5].to_vec();
    println!("{}", minimum_operations(nums));
}
