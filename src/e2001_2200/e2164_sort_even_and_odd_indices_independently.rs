fn sort_even_odd(nums: Vec<i32>) -> Vec<i32> {
    let mut odds = vec![];
    let mut evens = vec![];
    let n = nums.len();

    for i in 0..n {
        if i%2==0 {
            odds.push(nums[i]);
        } else {
            evens.push(nums[i]);
        }
    }

    odds.sort_unstable_by(|a, b| b.cmp(a));
    evens.sort_unstable();

    let mut res = vec![];
    let mut even = 0;
    let mut odd = 0;
    for i in 0..n {
        if i%2 == 0 {
            res.push(evens[even]);
            even += 1;
        } else {
            res.push(odds[odd]);
            odd += 1;
        }
    }

    res
}

pub fn main() {
    let nums = [4,1,2,3].to_vec();
    println!("{:?}", sort_even_odd(nums));
}
