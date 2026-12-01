use std::collections::BinaryHeap;

#[derive(Debug, PartialEq)]
struct Prob(f64);

impl Eq for Prob {}

impl Ord for Prob {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialOrd for Prob {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn max_probability(n: i32, edges: Vec<Vec<i32>>, succ_prob: Vec<f64>, start_node: i32, end_node: i32) -> f64 {
    let start_node = start_node as usize;
    let end_node = end_node as usize;
    let n = n as usize;
    let mut graph = vec![vec![]; n];
    for (i, edge) in edges.iter().enumerate() {
        let (a, b) = (edge[0] as usize, edge[1] as usize);
        graph[a].push((b, succ_prob[i]));
        graph[b].push((a, succ_prob[i]));
    }

    let mut dist = vec![0f64; n];
    dist[start_node] = 1f64;

    let mut heap = BinaryHeap::new();
    heap.push((Prob(1f64), start_node));

    while let Some((d, u)) = heap.pop() {
        if d.0 < dist[u] {
            continue;
        }

        if u == end_node {
            return d.0;
        }

        for &(node, prob) in &graph[u] {
            if d.0 * prob > dist[node] {
                dist[node] = d.0 * prob;
                heap.push((Prob(prob * d.0), node));
            }
        }
    }

    0f64
}

pub fn main() {
    let n = 3;
    let edges = [[0,1],[1,2],[0,2]].into_iter().map(Vec::from).collect();
    let succ_prob = [0.5,0.5,0.2].to_vec();
    let start_node = 0;
    let end_node = 2;
    println!("{}", max_probability(n, edges, succ_prob, start_node, end_node));
}
