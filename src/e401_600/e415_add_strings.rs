fn add_strings(num1: String, num2: String) -> String {
    let mut num1 = num1.into_bytes();
    let mut num2 = num2.into_bytes();
    let mut extra = 0;
    let mut res = String::new();
    while !num1.is_empty() || !num2.is_empty() || extra > 0 {
        let a = (num1.pop().unwrap_or(b'0') - b'0') as i32;
        let b = (num2.pop().unwrap_or(b'0') - b'0') as i32;
        let val = a + b + extra;
        res = format!("{}{res}", val % 10);
        extra = val / 10;
    }

    res
}

pub fn main() {
    let num1 = "11".to_string();
    let num2 = "123".to_string();
    println!("{}", add_strings(num1, num2));
}
