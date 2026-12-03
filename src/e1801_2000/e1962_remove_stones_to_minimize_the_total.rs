use std::collections::BinaryHeap;

fn min_stone_sum(piles: Vec<i32>, k: i32) -> i32 {
    let mut heap = piles.into_iter().collect::<BinaryHeap<_>>();
    for _ in 0..k {
        if heap.is_empty() {
            return 0;
        }

        let pile = heap.pop().unwrap();
        heap.push(pile-pile/2);
    }

    heap.into_iter().sum()
}

pub fn main() {
    let piles = [5,4,9].to_vec();
    let k = 2;
    println!("{}", min_stone_sum(piles, k));
}
