use std::collections::HashMap;

fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
    let mut hashmap = HashMap::new();
    let n = nums.len();
    for i in 0..n {
        hashmap.insert(nums[i], i);
    }

    for operation in operations {
        let i = hashmap.remove(&operation[0]).unwrap();
        nums[i] = operation[1];
        hashmap.insert(nums[i], i);
    }

    nums
}

pub fn main() {
    let nums = [1,2,4,6].to_vec();
    let operations = [[1,3],[4,7],[6,1]].into_iter().map(Vec::from).collect();
    println!("{:?}", array_change(nums, operations));
}
