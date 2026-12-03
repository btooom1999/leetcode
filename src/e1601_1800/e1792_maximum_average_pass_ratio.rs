use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq)]
struct Ratio {
    x: i32,
    y: i32,
}

impl Ord for Ratio {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let a = self.x as f64 / self.y as f64;
        let next_a = (self.x as f64 + 1f64) / (self.y as f64 + 1f64);
        let b = other.x as f64 / other.y as f64;
        let next_b = (other.x as f64 + 1f64) / (other.y as f64 + 1f64);

        (next_a-a).total_cmp(&(next_b-b))
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn max_average_ratio(classes: Vec<Vec<i32>>, mut extra_students: i32) -> f64 {
    let mut heap = BinaryHeap::new();

    let mut res = 0f64;
    for class in &classes {
        heap.push(Ratio { x: class[0], y: class[1] });
        res += class[0] as f64 / class[1] as f64;
    }

    while extra_students > 0 {
        let mut ratio = heap.pop().unwrap();
        res -= ratio.x as f64 / ratio.y as f64;
        ratio.x += 1;
        ratio.y += 1;
        res += ratio.x as f64 / ratio.y as f64;
        heap.push(ratio);
        extra_students -= 1;
    }

    res / classes.len() as f64
}

pub fn main() {
    let classes = [[1,2],[3,5],[2,2]].into_iter().map(Vec::from).collect();
    let extra_students = 2;
    println!("{}", max_average_ratio(classes, extra_students));
}
