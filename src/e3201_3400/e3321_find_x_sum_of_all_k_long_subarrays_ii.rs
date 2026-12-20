use std::collections::{BTreeSet, HashMap};

fn find_x_sum(nums: Vec<i32>, k: i32, x: i32) -> Vec<i64> {
    let mut store = BTreeSet::new();
    let mut btreeset = BTreeSet::new();
    let mut hashmap = HashMap::<_, i32>::new();
    let x = x as usize;
    let k = k as usize;

    let mut i = 0;
    let mut sum = 0;
    let mut res = vec![];
    for (j, &num) in nums.iter().enumerate() {
        let count = hashmap.entry(num).or_default();
        store.remove(&(*count, num));
        if btreeset.remove(&(*count, num)) {
            sum -= *count as i64 * num as i64;
        }

        *count += 1;
        sum += *count as i64 * num as i64;
        btreeset.insert((*count, num));

        if btreeset.len() > x {
            let (count, num) = btreeset.pop_first().unwrap();
            sum -= count as i64 * num as i64;
            store.insert((count, num));
        }

        if j >= k-1 {
            res.push(sum);

            let count = hashmap.get_mut(&nums[i]).unwrap();
            store.remove(&(*count, nums[i]));
            if btreeset.remove(&(*count, nums[i])) {
                sum -= *count as i64 * nums[i] as i64;
            }

            *count -= 1;
            if *count > 0 {
                store.insert((*count, nums[i]));
            }

            if btreeset.len() < x && let Some((count, num)) = store.pop_last() {
                sum += count as i64 * num as i64;
                btreeset.insert((count, num));
            }

            i += 1;
        }
    }

    res
}

pub fn main() {
    let nums = [3,8,7,8,7,5].to_vec();
    let k = 2;
    let x = 2;
    println!("{:?}", find_x_sum(nums, k, x));
}
