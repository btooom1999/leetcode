fn find_score(nums: Vec<i32>) -> i64 {
    let n = nums.len();
    let mut sorted_nums = nums.iter().cloned().enumerate().collect::<Vec<_>>();
    sorted_nums.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

    let mut visited = vec![false; n];
    let mut res = 0;

    for i in 0..n {
        let k = sorted_nums[i].0;
        if !visited[k] {
            res += sorted_nums[i].1 as i64;
            visited[k] = true;
            if k+1<n {
                visited[k+1] = true;
            }
            if k>0 {
                visited[k-1] = true;
            }
        }
    }

    res
}

pub fn main() {
    let nums = [2,3,5,1,3,2].to_vec();
    println!("{}", find_score(nums));
}
