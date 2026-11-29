use std::collections::BTreeMap;

fn continuous_subarrays(nums: Vec<i32>) -> i64 {
    let mut btreemap = BTreeMap::<_, i32>::new();
    let n = nums.len();
    let mut i = 0;
    let mut res = 0;
    for j in 0..n {
        while let Some(first) = btreemap.first_key_value() && (first.0-nums[j]).abs() > 2 {
            res += (j - i) as i64;
            let val = btreemap.get_mut(&nums[i]).unwrap();
            *val -= 1;
            if *val == 0 {
                btreemap.remove(&nums[i]);
            }
            i += 1;
        }

        while let Some(last) = btreemap.last_key_value() && (last.0-nums[j]).abs() > 2 {
            res += (j - i) as i64;
            let val = btreemap.get_mut(&nums[i]).unwrap();
            *val -= 1;
            if *val == 0 {
                btreemap.remove(&nums[i]);
            }
            i += 1;
        }

        *btreemap.entry(nums[j]).or_default() += 1;
    }

    res += (n-i) as i64 * (n-i+1) as i64 / 2;
    res
}

pub fn main() {
    let nums = [5,4,2,4].to_vec();
    println!("{}", continuous_subarrays(nums));
}
