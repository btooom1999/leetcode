use std::collections::HashMap;

fn check_if_exist(arr: Vec<i32>) -> bool {
    let mut hashmap = HashMap::<_, usize>::new();
    let n = arr.len();
    for i in 0..n {
        hashmap.insert(arr[i], i);
    }

    for i in 0..n {
        if arr[i] % 2 == 0 && let Some(&j) = hashmap.get(&(arr[i]/2)) && i != j {
            return true;
        }
    }

    false
}

pub fn main() {
    let arr = [10,2,5,3].to_vec();
    println!("{}", check_if_exist(arr));
}
