use std::{cmp::Reverse, collections::BinaryHeap};

fn unmarked_sum_array(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i64> {
    let mut heap = BinaryHeap::new();
    let n = nums.len();
    let mut sum = 0;
    for i in 0..n {
        heap.push(Reverse((nums[i], i)));
        sum += nums[i] as i64;
    }

    let mut marked = vec![false; n];
    let mut res = vec![];

    for query in queries {
        let i = query[0] as usize;
        if !marked[i] {
            sum -= nums[i] as i64;
        }
        marked[i] = true;

        let mut k = query[1];
        while k > 0 && !heap.is_empty() {
            let (num, i) = heap.pop().unwrap().0;
            if !marked[i] {
                marked[i] = true;
                k -= 1;
                sum -= num as i64;
            }
        }

        res.push(sum);
    }

    res
}

pub fn main() {
    let nums = [1,2,2,1,2,3,1].to_vec();
    let queries = [[1,2],[3,3],[4,2]].into_iter().map(Vec::from).collect();
    println!("{:?}", unmarked_sum_array(nums, queries));
}
