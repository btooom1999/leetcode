fn replace_digits(s: String) -> String {
    let mut s = s.into_bytes();
    let n = s.len();
    for i in 0..n {
        if s[i].is_ascii_digit() {
            s[i] = b'a' + (s[i-1] - b'a' + (s[i] - b'0')) % 26;
        }
    }

    String::from_utf8(s).unwrap()
}

pub fn main() {
    let s = "z1c1e1".to_string();
    println!("{}", replace_digits(s));
}
