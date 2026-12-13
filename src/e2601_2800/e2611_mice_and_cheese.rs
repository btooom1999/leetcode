fn mice_and_cheese(reward1: Vec<i32>, reward2: Vec<i32>, k: i32) -> i32 {
    let k = k as usize;
    let n = reward1.len();
    let mut indexes = (0..n).collect::<Vec<_>>();
    indexes.sort_by_key(|&i| reward1[i]-reward2[i]);

    indexes.into_iter().enumerate().fold(0, |acc, x| {
        acc + if x.0 < n-k {
            reward2[x.1]
        } else {
            reward1[x.1]
        }
    })
}

pub fn main() {
    let reward1 = [2,2,2,3].to_vec();
    let reward2 = [4,5,6,1].to_vec();
    let k = 3;
    println!("{}", mice_and_cheese(reward1, reward2, k));
}
