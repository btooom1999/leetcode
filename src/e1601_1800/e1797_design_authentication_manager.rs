use std::collections::HashMap;

#[derive(Debug)]
struct AuthenticationManager {
    time_to_live: i32,
    hashmap: HashMap<String, (i32, i32)>,
}

impl AuthenticationManager {
    fn new(time_to_live: i32) -> Self {
        Self { time_to_live, hashmap: HashMap::new() }
    }

    fn generate(&mut self, token_id: String, current_time: i32) {
        if self.hashmap.get(&token_id).is_none_or(|v| v.1 <= current_time) {
            let val = self.hashmap.entry(token_id).or_default();
            *val = (current_time, current_time+self.time_to_live);
        }
    }

    fn renew(&mut self, token_id: String, current_time: i32) {
        self.hashmap.entry(token_id).and_modify(|v| {
            if v.0 <= current_time && current_time < v.1 {
                v.1 = current_time+self.time_to_live;
            }
        });
    }

    fn count_unexpired_tokens(&self, current_time: i32) -> i32 {
        let mut count = 0;
        for v in self.hashmap.values() {
            count += (v.0 <= current_time && current_time < v.1) as i32
        }

        count
    }
}

pub fn main() {}

