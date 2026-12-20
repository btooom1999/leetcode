use std::{cmp::Reverse, collections::BinaryHeap};

fn min_time_to_reach(move_time: Vec<Vec<i32>>) -> i32 {
    let (n, m) = (move_time.len(), move_time[0].len());
    let mut shortest = vec![vec![i32::MAX; m]; n];
    shortest[0][0] = 0;

    let mut heap = BinaryHeap::from([Reverse((0,1,0,0))]);
    while let Some(Reverse((point, step, i, j))) = heap.pop() {
        if shortest[i][j] != point {
            continue;
        }

        if i == n-1 && j == m-1 {
            return point;
        }

        for direct in [(1,0), (-1,0), (0,1), (0,-1)] {
            let i = if direct.0 >= 0 { i + direct.0 as usize } else { i.wrapping_sub(1) };
            let j = if direct.1 >= 0 { j + direct.1 as usize } else { j.wrapping_sub(1) };
            if i < n && j < m {
                let point = point.max(move_time[i][j]) + step;
                if shortest[i][j] > point {
                    shortest[i][j] = point;
                    heap.push(Reverse((point, ((step+1)%3).max(1), i, j)));
                }
            }
        }
    }

    unreachable!()
}

pub fn main() {
    let move_time = [[0,4],[4,4]].into_iter().map(Vec::from).collect();
    println!("{}", min_time_to_reach(move_time));
}
