use std::cmp::Reverse;

fn max_star_sum(vals: Vec<i32>, mut edges: Vec<Vec<i32>>, k: i32) -> i32 {
    edges.sort_unstable_by_key(|edge| Reverse(vals[edge[0] as usize]+vals[edge[1] as usize]));

    let k = k as usize;
    let n = vals.len();
    let mut heaps = vec![(0, 0); n];
    let mut max = i32::MIN;
    for i in 0..n {
        heaps[i].0 += vals[i];
        max = max.max(heaps[i].0);
    }

    for edge in edges {
        let (a, b) = (edge[0] as usize, edge[1] as usize);

        if heaps[a].1 < k {
            heaps[a].0 += vals[b];
            heaps[a].1 += 1;
            max = max.max(heaps[a].0);
        }

        if heaps[b].1 < k {
            heaps[b].0 += vals[a];
            heaps[b].1 += 1;
            max = max.max(heaps[b].0);
        }
    }

    max
}

pub fn main() {
    let vals = [1,2,3,4,10,-10,-20].to_vec();
    let edges = [[0,1],[1,2],[1,3],[3,4],[3,5],[3,6]].into_iter().map(Vec::from).collect();
    let k = 2;
    println!("{}", max_star_sum(vals, edges, k));
}
