fn is_possible_to_cut_path(grid: Vec<Vec<i32>>) -> bool {
    let (m, n) = (grid.len(), grid[0].len());
    let mut from_start = vec![vec![false; n]; m];
    from_start[0][0] = grid[0][0] == 1;
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == 1 {
                if i>0 && from_start[i-1][j] {
                    from_start[i][j] = true;
                }
                if j>0 && from_start[i][j-1] {
                    from_start[i][j] = true;
                }
            }
        }
    }

    let mut to_end = vec![vec![false; n]; m];
    to_end[m-1][n-1] = grid[m-1][n-1] == 1;
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            if grid[i][j] == 1 {
                if i+1 < m && to_end[i+1][j] {
                    to_end[i][j] = true;
                }
                if j+1 < n && to_end[i][j+1] {
                    to_end[i][j] = true;
                }
            }
        }
    }

    let mut dp = vec![0; m+n-1];
    for i in 0..m {
        for j in 0..n {
            if from_start[i][j] && to_end[i][j] {
                dp[i+j] += 1;
            }
        }
    }

    for i in 1..m+n-2 {
        if dp[i] < 2 {
            return true;
        }
    }

    false
}

pub fn main() {
    let grid = [[1,1,1,1],[1,0,0,1],[1,0,0,1],[1,0,0,1]].into_iter().map(Vec::from).collect();
    println!("{}", is_possible_to_cut_path(grid));
}
