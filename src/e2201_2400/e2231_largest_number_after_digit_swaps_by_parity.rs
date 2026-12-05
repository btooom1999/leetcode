use std::{cmp::Reverse, collections::BinaryHeap};

fn largest_integer(mut num: i32) -> i32 {
    let mut even_heap = BinaryHeap::new();
    let mut odd_heap = BinaryHeap::new();

    let mut temp = num;
    while temp > 0 {
        let value = temp % 10;
        if value % 2 == 0 {
            even_heap.push(Reverse(value));
        } else {
            odd_heap.push(Reverse(value));
        }

        temp /= 10;
    }

    let mut extra = 1;
    let mut prev_value = 0;
    while num > 0 {
        let value = num % 10;
        let smallest = if value % 2 == 0 {
            even_heap.pop().unwrap()
        } else {
            odd_heap.pop().unwrap()
        }.0;

        prev_value += smallest * extra;
        extra *= 10;
        num /= 10;
    }

    prev_value
}

pub fn main() {
    let num = 65875;
    println!("{}", largest_integer(num));
}
