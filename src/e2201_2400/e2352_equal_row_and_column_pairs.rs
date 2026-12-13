use std::collections::HashMap;

const BASE: i64 = 100_003;
const MOD: i64 = 2i64.pow(60)-1;

fn equal_pairs(grid: Vec<Vec<i32>>) -> i32 {
    let mut hashmap = HashMap::<_, i32>::new();
    let n = grid.len();

    for i in 0..n {
        let mut hashed = 0;
        for j in 0..n {
            hashed = hashed * BASE % MOD + grid[j][i] as i64;
        }

        *hashmap.entry(hashed).or_default() += 1;
    }

    let mut res = 0;
    for i in 0..n {
        let mut hashed = 0;
        for j in 0..n {
            hashed = hashed * BASE % MOD + grid[i][j] as i64;
        }

        res += *hashmap.get(&hashed).unwrap_or(&0);
    }

    res
}

pub fn main() {
    let grid = [[3,1,2,2],[1,4,4,5],[2,4,2,2],[2,4,2,2]].into_iter().map(Vec::from).collect();
    println!("{}", equal_pairs(grid));
}
