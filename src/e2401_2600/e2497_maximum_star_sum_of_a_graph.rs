fn max_star_sum(vals: Vec<i32>, edges: Vec<Vec<i32>>, k: i32) -> i32 {
    0
}

pub fn main() {
    let vals = [1,2,3,4,10,-10,-20].to_vec();
    let edges = [[0,1],[1,2],[1,3],[3,4],[3,5],[3,6]].into_iter().map(Vec::from).collect();
    let k = 2;
    println!("{}", max_star_sum(vals, edges, k));
}
