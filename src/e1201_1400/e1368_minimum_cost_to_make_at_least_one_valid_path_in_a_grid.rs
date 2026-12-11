use std::collections::VecDeque;

fn min_cost(grid: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut costs = vec![vec![i32::MAX; n]; m];
    costs[0][0] = 0;
    let mut q = VecDeque::from([(0, 0, 0)]);

    let get_direct = |val: i32| -> (i32, i32) {
        match val {
            1 => (0, 1),
            2 => (0, -1),
            3 => (1, 0),
            _ => (-1, 0),
        }
    };

    while let Some((i, j, cost)) = q.pop_front() {
        if cost != costs[i][j] || (i == m-1 && j == n-1) {
            continue;
        }

        for direct in [(0,1), (0,-1), (1,0), (-1,0)] {
            let ni = if direct.0 >= 0 { i + direct.0 as usize } else { i.wrapping_sub(1) };
            let nj = if direct.1 >= 0 { j + direct.1 as usize } else { j.wrapping_sub(1) };
            if ni < m && nj < n {
                if direct == get_direct(grid[i][j]) && cost < costs[ni][nj] {
                    costs[ni][nj] = cost;
                    q.push_front((ni, nj, cost));
                } else if direct != get_direct(grid[i][j]) && cost+1 < costs[ni][nj] {
                    costs[ni][nj] = cost+1;
                    q.push_back((ni, nj, cost+1));
                }
            }
        }
    }

    costs[m-1][n-1]
}

pub fn main() {
    let grid = [[1,1,1,1],[2,2,2,2],[1,1,1,1],[2,2,2,2]].into_iter().map(Vec::from).collect();
    println!("{}", min_cost(grid));
}
