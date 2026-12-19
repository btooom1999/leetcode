fn shift_distance(s: String, t: String, next_cost: Vec<i32>, previous_cost: Vec<i32>) -> i64 {
    let mut forward = [0; 53];
    let mut backward = [0; 53];

    for i in 0..52 {
        forward[i+1] = forward[i] + next_cost[i%26] as i64;
        backward[i+1] = backward[i] + previous_cost[(i+1)%26] as i64;
    }

    let mut res = 0;
    for (c1, c2) in s.chars().zip(t.chars()) {
        let (x, y) = ((c1 as u8 - b'a') as usize, (c2 as u8 - b'a') as usize);

        let a = forward[y + if y < x { 26 } else { 0 } ] - forward[x];
        let b = backward[x + if x < y { 26 } else { 0 }] - backward[y];
        res += a.min(b);
    }

    res
}

pub fn main() {
    let s = "abab".to_string();
    let t = "baba".to_string();
    let next_cost = [100,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0].to_vec();
    let previous_cost = [1,100,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0].to_vec();
    println!("{}", shift_distance(s, t, next_cost, previous_cost));
}
