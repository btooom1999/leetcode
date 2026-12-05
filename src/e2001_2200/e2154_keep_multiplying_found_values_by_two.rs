use std::collections::HashSet;

fn find_final_value(nums: Vec<i32>, mut original: i32) -> i32 {
    let nums = nums.into_iter().collect::<HashSet<_>>();
    while nums.contains(&original) {
        original *= 2;
    }

    original
}

pub fn main() {
    let nums = [5,3,6,1,12].to_vec();
    let original = 3;
    println!("{}", find_final_value(nums, original));
}
