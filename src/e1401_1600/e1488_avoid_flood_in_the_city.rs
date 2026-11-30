use std::collections::{BTreeSet, HashMap};

fn avoid_flood(rains: Vec<i32>) -> Vec<i32> {
    let n = rains.len();
    let mut btreeset = BTreeSet::new();
    let mut floods = HashMap::<_, usize>::new();
    let mut ans = vec![-1; n];

    for j in 0..n {
        if rains[j] == 0 {
            btreeset.insert(j);
            continue;
        }

        if let Some(&i) = floods.get(&rains[j]) {
            if let Some(&idx) = btreeset.range(i..).next() {
                ans[idx] = rains[j];
                btreeset.remove(&idx);
            } else {
                return vec![];
            }
        }

        floods.insert(rains[j], j);
    }

    if let Some(date) = ans.iter().position(|&v| v == -1) {
        while let Some(idx) = btreeset.pop_first() {
            ans[idx] = (date+1) as i32;
        }
    }

    ans
}

pub fn main() {
    let rains = [1,0,2,0,3,0,2,0,0,0,1,2,3].to_vec();
    println!("{:?}", avoid_flood(rains));
}
