use std::collections::VecDeque;

fn minimum_obstacles(grid: Vec<Vec<i32>>) -> i32 {
    let (n, m) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![i32::MAX; m]; n];
    dist[0][0] = 0;
    let mut q = VecDeque::from([(0, 0, 0)]);
    while let Some((i, j, stones)) = q.pop_front() {
        if stones > dist[i][j] || (i == n-1 && j == m-1) {
            continue;
        }

        for direct in [(1,0), (-1,0), (0,1), (0,-1)] {
            let i = if direct.0 >= 0 { i + direct.0 as usize } else { i.wrapping_sub(1) };
            let j = if direct.1 >= 0 { j + direct.1 as usize } else { j.wrapping_sub(1) };
            if i < n && j < m {
                if grid[i][j] == 1 && stones+1 < dist[i][j] {
                    q.push_back((i, j, stones+1));
                    dist[i][j] = stones+1;
                } else if grid[i][j] == 0 && stones < dist[i][j] {
                    dist[i][j] = stones;
                    q.push_front((i, j, stones));
                }
            }
        }
    }

    dist[n-1][m-1]
}

pub fn main() {
    let grid = [[0,1,1],[1,1,0],[1,1,0]].into_iter().map(Vec::from).collect();
    println!("{}", minimum_obstacles(grid));
}
