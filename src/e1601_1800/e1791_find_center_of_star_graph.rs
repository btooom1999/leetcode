fn find_center(edges: Vec<Vec<i32>>) -> i32 {
    let n = edges.len()+1;
    let mut graph = vec![0; n+1];
    for edge in edges {
        let (a, b) = (edge[0] as usize, edge[1] as usize);
        graph[a] += 1;
        graph[b] += 1;
    }

    graph.into_iter().enumerate().find(|v| v.1 == n-1).unwrap().0 as i32
}

pub fn main() {
    let edges = [[1,2],[2,3],[4,2]].into_iter().map(Vec::from).collect();
    println!("{}", find_center(edges));
}
