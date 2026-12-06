use std::collections::VecDeque;

fn shortest_path(grid: Vec<Vec<i32>>, k: i32) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![i32::MAX; n]; m];
    dist[0][0] = 0;
    let mut q = VecDeque::from([(0, 0, 0, k)]);

    while let Some((i, j, d, k)) = q.pop_front() {
        if d > dist[i][j] || (i == m-1 && j == n-1) {
            continue;
        }

        for direct in [(0,1), (0,-1), (1,0), (-1,0)] {
            let i = if direct.0 >= 0 { i + direct.0 as usize } else { i.wrapping_sub(1) };
            let j = if direct.1 >= 0 { j + direct.1 as usize } else { j.wrapping_sub(1) };

            if i < m && j < n {
                if grid[i][j] == 1 && k>0 && d+1 < dist[i][j] {
                    q.push_back((i, j, d+1, k-1));
                    dist[i][j] = d+1;
                } else if grid[i][j] == 0 && d+1 < dist[i][j] {
                    q.push_front((i, j, d+1, k));
                    dist[i][j] = d+1;
                }
            }
        }
    }

    if dist[m-1][n-1] == i32::MAX { -1 } else { dist[m-1][n-1] }
}

pub fn main() {
    let grid = [[0,0,0],[1,1,0],[0,0,0],[0,1,1],[0,0,0]].into_iter().map(Vec::from).collect();
    let k = 1;
    println!("{}", shortest_path(grid, k));
}
