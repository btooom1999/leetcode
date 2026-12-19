fn shifting_letters(s: String, shifts: Vec<Vec<i32>>) -> String {
    let n = s.len();
    let mut prefix = vec![0i32; n+1];

    for shift in shifts {
        if shift[2] == 1 {
            prefix[shift[0] as usize] += 1;
            prefix[shift[1] as usize + 1] -= 1;
        } else {
            prefix[shift[0] as usize] -= 1;
            prefix[shift[1] as usize + 1] += 1;
        }
    }

    for i in 1..n {
        prefix[i] += prefix[i-1];
    }

    let mut s = s.into_bytes();
    for (i, b) in s.iter_mut().enumerate() {
        if prefix[i] < 0 {
            *b = b'z' - (b'z' - *b + (prefix[i].abs() % 26) as u8) % 26;
        } else {
            *b = b'a' + (*b - b'a' + (prefix[i] % 26) as u8) % 26;
        }
    }

    String::from_utf8(s).unwrap()
}

pub fn main() {
    let s = "abc".to_string();
    let shifts = [[0,1,0],[1,2,1],[0,2,1]].into_iter().map(Vec::from).collect();
    println!("{}", shifting_letters(s, shifts));
}
