use std::collections::BTreeMap;

fn prime_subarray(nums: Vec<i32>, k: i32) -> i32 {
    let mut btreemap = BTreeMap::<_, i32>::new();

    let max = *nums.iter().max().unwrap() as usize + 1;
    let mut primes = vec![true; max];
    primes[0] = false;
    primes[1] = false;

    for i in 2..max {
        if primes[i] {
            for i in (i*i..max).step_by(i) {
                primes[i] = false;
            }
        }
    }

    let n = nums.len();
    let mut limit = vec![n; n];
    let mut i = 0;
    for j in 0..n {
        if !primes[nums[j] as usize] {
            continue;
        }

        *btreemap.entry(nums[j]).or_default() += 1;

        while let (Some(&first), Some(&last)) = (
            btreemap.first_key_value().map(|v| v.0),
            btreemap.last_key_value().map(|v| v.0)
        ) && (first-last).abs() > k {
            if primes[nums[i] as usize] {
                let val = btreemap.get_mut(&nums[i]).unwrap();
                limit[i] = j;
                *val -= 1;
                if *val == 0 {
                    btreemap.remove(&nums[i]);
                }
            }

            i += 1;
        }
    }

    let mut count = 1;
    let mut prev = None;
    let mut res = 0;
    for j in 0..n {
        if !primes[nums[j] as usize] {
            count += 1;
            continue;
        }

        if let Some((i, prev_count)) = prev {
            res += prev_count * (limit[i] - j);
        }

        prev = Some((j, count));
        count = 1;
    }

    res as i32
}
pub fn main() {
    let nums = [17291,1543,3547,21059].to_vec();
    let k = 11006;
    println!("{}", prime_subarray(nums, k));
}
