fn shifting_letters(s: String, shifts: Vec<i32>) -> String {
    let n = s.len();
    let mut suffix = vec![0; n];
    for i in (0..n).rev() {
        suffix[i] = shifts[i] as i64 + if i+1 < n { suffix[i+1] } else { 0 };
    }

    let mut s = s.into_bytes();
    for i in 0..n {
        let shift = (suffix[i] % 26) as u8;
        s[i] = b'a' + (s[i] - b'a' + shift) % 26;
    }

    String::from_utf8(s).unwrap()
}

pub fn main() {
    let s = "abc".to_string();
    let shifts = [3,5,90].to_vec();
    println!("{}", shifting_letters(s, shifts));
}
