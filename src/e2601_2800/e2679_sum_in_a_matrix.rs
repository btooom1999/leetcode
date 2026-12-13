fn matrix_sum(mut nums: Vec<Vec<i32>>) -> i32 {
    for row in nums.iter_mut() {
        row.sort_unstable_by(|a, b| b.cmp(a));
    }

    let (m, n) = (nums.len(), nums[0].len());
    let mut res = 0;
    for j in 0..n {
        let mut max = 0;
        for i in 0..m {
            max = max.max(nums[i][j]);
        }

        res += max;
    }

    res
}

pub fn main() {
    let nums = [[7,2,1],[6,4,2],[6,5,3],[3,2,1]].into_iter().map(Vec::from).collect();
    println!("{}", matrix_sum(nums));
}
