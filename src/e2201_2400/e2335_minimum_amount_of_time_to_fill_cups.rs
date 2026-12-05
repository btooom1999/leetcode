fn fill_cups(amount: Vec<i32>) -> i32 {
    let a = amount.iter().sum::<i32>();
    let b = *amount.iter().max().unwrap();

    (a/2 + a%2).max(b)
}

pub fn main() {
    let amount = [5,4,4].to_vec();
    println!("{}", fill_cups(amount));
}
