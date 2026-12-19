use std::collections::BinaryHeap;

fn results_array(queries: Vec<Vec<i32>>, k: i32) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    let k = k as usize;
    let mut res = vec![];
    for query in queries {
        heap.push(query[0].abs() + query[1].abs());
        if heap.len() > k {
            heap.pop();
        }

        if heap.len() < k {
            res.push(-1);
        } else {
            res.push(*heap.peek().unwrap());
        }
    }

    res
}

pub fn main() {
    let queries = [[1,2],[3,4],[2,3],[-3,0]].into_iter().map(Vec::from).collect();
    let k = 2;
    println!("{:?}", results_array(queries, k));
}
