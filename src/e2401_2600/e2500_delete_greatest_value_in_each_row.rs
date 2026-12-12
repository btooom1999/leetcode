fn delete_greatest_value(mut grid: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    for row in grid.iter_mut() {
        row.sort_unstable_by(|a, b| b.cmp(a));
    }

    let mut res = 0;
    for j in 0..n {
        let mut max = 0;
        for i in 0..m {
            max = max.max(grid[i][j]);
        }

        res += max;
    }

    res
}

pub fn main() {
    let grid = [[1,2,4],[3,3,1]].into_iter().map(Vec::from).collect();
    println!("{}", delete_greatest_value(grid));
}
