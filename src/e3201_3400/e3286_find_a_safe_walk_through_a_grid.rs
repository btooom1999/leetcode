use std::collections::VecDeque;

fn find_safe_walk(grid: Vec<Vec<i32>>, mut health: i32) -> bool {
    let (m, n) = (grid.len(), grid[0].len());
    let mut healths = vec![vec![0; n]; m];
    if grid[0][0] == 1 { health -= 1; }
    healths[0][0] = health;
    let mut q = VecDeque::from([(0, 0, health)]);

    while let Some((i, j, health)) = q.pop_front() {
        if health != healths[i][j] || (i == m-1 && j == n-1) {
            continue;
        }

        for direct in [(0,1), (0,-1), (1,0), (-1,0)] {
            let i = if direct.0 >= 0 { i + direct.0 as usize } else { i.wrapping_sub(1) };
            let j = if direct.1 >= 0 { j + direct.1 as usize } else { j.wrapping_sub(1) };
            if i < m && j < n {
                if grid[i][j] == 1 && health-1 > healths[i][j] {
                    healths[i][j] = health-1;
                    q.push_back((i, j, health-1));
                } else if grid[i][j] == 0 && health > healths[i][j] {
                    healths[i][j] = health;
                    q.push_front((i, j, health));
                }
            }
        }
    }

    healths[m-1][n-1] > 0
}

pub fn main() {
    let grid = [[0,1,0,0,0],[0,1,0,1,0],[0,0,0,1,0]].into_iter().map(Vec::from).collect();
    let health = 1;
    println!("{}", find_safe_walk(grid, health));
}
