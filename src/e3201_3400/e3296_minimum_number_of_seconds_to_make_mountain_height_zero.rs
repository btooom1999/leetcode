use std::{cmp::Reverse, collections::BinaryHeap};

fn min_number_of_seconds(mut mountain_height: i32, worker_times: Vec<i32>) -> i64 {
    let mut res = 0;
    let mut heap = BinaryHeap::new();
    for i in 0..worker_times.len() {
        heap.push(Reverse((worker_times[i] as i64, 2, worker_times[i] as i64)));
    }

    while mountain_height > 0 {
        let (seconds, count, time) = heap.pop().unwrap().0;
        let value = seconds + count * time;
        heap.push(Reverse((value, count+1, time)));
        mountain_height -= 1;
        res = res.max(seconds);
    }

    res
}

pub fn main() {
    let mountain_height = 4;
    let worker_times = [2,1,1].to_vec();
    println!("{}", min_number_of_seconds(mountain_height, worker_times));
}
