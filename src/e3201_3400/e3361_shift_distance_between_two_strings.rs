fn shift_distance(s: String, t: String, next_cost: Vec<i32>, previous_cost: Vec<i32>) -> i64 {
    let mut res = 0;

    for (c1, c2) in s.chars().zip(t.chars()) {
        if c1 != c2 {
            let mut cost1 = 0;
            let mut curr = c1;
            while curr != c2 {
                cost1 += next_cost[(curr as u8 - b'a') as usize] as i64;
                curr = (curr as u8 + 1) as char;
                if curr > 'z' {
                    curr = 'a';
                }
            }

            let mut cost2 = 0;
            curr = c1;
            while curr != c2 {
                cost2 += previous_cost[(curr as u8 - b'a') as usize] as i64;
                curr = (curr as u8 - 1) as char;
                if curr < 'a' {
                    curr = 'z';
                }
            }

            res += cost1.min(cost2);
        }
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
