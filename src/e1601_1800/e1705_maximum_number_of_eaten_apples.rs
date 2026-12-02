use std::{cmp::Reverse, collections::BinaryHeap};

fn eaten_apples(apples: Vec<i32>, days: Vec<i32>) -> i32 {
    let n = apples.len();
    let mut min_heap = BinaryHeap::new();
    let mut res = 0;
    let mut date = 0;
    for i in 0..n {
        if apples[i] > 0 {
            min_heap.push((Reverse(i as i32 + days[i]), apples[i]));
        }

        while min_heap.peek().is_some_and(|v| v.0.0 <= date) {
            min_heap.pop();
        }

        if let Some((rooted_date, apples)) = min_heap.pop() {
            res += 1;
            if apples > 1 {
                min_heap.push((rooted_date, apples-1));
            }
        }

        date += 1;
    }

    while let Some((Reverse(rooted_date), apples)) = min_heap.pop() {
        if rooted_date <= date {
            continue;
        }

        let amount = (rooted_date-date).min(apples);
        date += amount;
        res += amount;
    }

    res
}

pub fn main() {
    let apples = [2,1,1,4,5].to_vec();
    let days = [10,10,6,4,2].to_vec();
    println!("{}", eaten_apples(apples, days));
}
