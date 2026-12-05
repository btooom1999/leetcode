use std::collections::BinaryHeap;

fn min_sum_square_diff(nums1: Vec<i32>, nums2: Vec<i32>, k1: i32, k2: i32) -> i64 {
    let k = k1 as i64 + k2 as i64;
    let mut data = (0..nums1.len()).map(|i| (nums1[i]-nums2[i]).abs()).collect::<Vec<_>>();
    data.sort_unstable();
    let n = data.len();

    let check = |data: &[i32], mut k: i64, diff: i32| -> (bool, i64) {
        let mut res = 0;
        let mut heap = BinaryHeap::new();
        for i in 0..n {
            if data[i] >= diff {
                k -= data[i] as i64 - diff as i64;
                if k < 0 {
                    return (false, 0);
                }

                res += diff as i64 * diff as i64;
                heap.push(diff);
            } else {
                res += data[i] as i64 * data[i] as i64;
            }
        }

        while diff > 0 && k > 0 && heap.peek() == Some(&diff) {
            heap.pop();
            res -= diff as i64 * diff as i64;
            res += (diff-1) as i64 * (diff-1) as i64;
            k -= 1;
        }

        (true, res)
    };

    let mut l = 0;
    let mut r = data[n-1]+1;
    let mut res = i64::MAX;
    while l < r {
        let m = (l+r)/2;
        let value = check(&data, k, m);
        if value.0 {
            r = m;
            res = res.min(value.1);
        } else {
            l = m+1;
        }
    }

    res
}

pub fn main() {
    let nums1 = [1,2,3,4].to_vec();
    let nums2 = [2,10,20,19].to_vec();
    let k1 = 0;
    let k2 = 0;
    println!("{}", min_sum_square_diff(nums1, nums2, k1, k2));
}
