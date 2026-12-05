use std::collections::HashMap;

fn maximum_sum(nums: Vec<i32>) -> i32 {
    let mut hashmap = HashMap::<_, Vec<i32>>::new();
    for num in nums {
        let mut sum = 0;
        let mut temp = num;
        while temp > 0 {
            sum += temp % 10;
            temp /= 10;
        }

        let val = hashmap.entry(sum).or_default();
        val.push(num);
        if val.len() == 3 {
            val.sort_unstable_by(|a, b| b.cmp(a));
            val.pop();
        }
    }

    let mut res = -1;
    for values in hashmap.values() {
        if values.len() == 2 {
            res = res.max(values[0] + values[1]);
        }
    }

    res
}

pub fn main() {
    let nums = [18,43,36,13,7].to_vec();
    println!("{}", maximum_sum(nums));
}
