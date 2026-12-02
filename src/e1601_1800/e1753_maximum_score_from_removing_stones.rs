fn maximum_score(a: i32, b: i32, c: i32) -> i32 {
    let sum = a + b + c;
    let largest = a.max(b).max(c);

    (sum-largest).min(sum/2)
}

pub fn main() {
    let a = 2;
    let b = 4;
    let c = 6;
    println!("{}", maximum_score(a, b, c));
}
