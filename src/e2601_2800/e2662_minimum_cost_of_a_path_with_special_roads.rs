use std::collections::{HashMap, VecDeque};

fn minimum_cost(start: Vec<i32>, target: Vec<i32>, mut special_roads: Vec<Vec<i32>>) -> i32 {
    special_roads.push(vec![target[0], target[1], 0, 0, 0]);

    let mut dist = HashMap::new();
    dist.insert((start[0], start[1]), 0);
    let mut q = VecDeque::from([(start[0], start[1], 0)]);

    let mut res = i32::MAX;
    while let Some((x, y, point)) = q.pop_front() {
        if dist.get(&(x, y)).is_some_and(|&v| v != point) {
            continue;
        }

        if x == target[0] && y == target[1] {
            res = res.min(point);
            continue;
        }

        for road in &special_roads {
            let (x1, y1, x2, y2, p) = (road[0], road[1], road[2], road[3], road[4]);
            let point = (x1 - x).abs() + (y1 - y).abs() + point;
            if x1 == x && y1 == y && dist.get(&(x2, y2)).is_none_or(|&v| v > point + p) {
                dist.insert((x2, y2), point+p);
                q.push_back((x2, y2, point+p));
            } else if x2 == x && y2 == y {
                continue;
            } else if dist.get(&(x1, y1)).is_none_or(|&v| v > point) {
                dist.insert((x1, y1), point);
                q.push_back((x1, y1, point));
            }
        }
    }

    res
}

pub fn main() {
    let start = [1,1].to_vec();
    let target = [4,5].to_vec();
    let special_roads = [[1,2,3,3,2],[3,4,4,5,1]].into_iter().map(Vec::from).collect();
    println!("{}", minimum_cost(start, target, special_roads));
}
