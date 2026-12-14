fn smallest_string(s: String) -> String {
    let mut s = s.into_bytes();
    let n = s.len();
    let mut i = 0;

    while i < n && s[i] == b'a' {
        i += 1;
    }

    if i == n {
        s[n-1] = b'z';
    } else {
        while i < n && s[i] != b'a' {
            s[i] -= 1;
            i += 1;
        }
    }

    String::from_utf8(s).unwrap()
}

pub fn main() {
    let s = "cbabc".to_string();
    println!("{}", smallest_string(s));
}
