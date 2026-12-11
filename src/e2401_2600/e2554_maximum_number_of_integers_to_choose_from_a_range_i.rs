fn max_count(banned: Vec<i32>, n: i32, max_sum: i32) -> i32 {
    let mut hashset = [true; 10_001];
    hashset[0] = false;

    for num in banned {
        hashset[num as usize] = false;
    }

    let mut sum = 0;
    let mut ans = 0;
    for num in 1..=n {
        if sum + num > max_sum {
            break;
        }

        if hashset[num as usize] {
            ans += 1;
            sum += num;
        }
    }

    ans
}

pub fn main() {

}
