use std::collections::{BTreeSet, HashMap};

struct NumberContainers {
    hashmap: HashMap<i32, i32>,
    btreemap: HashMap<i32, BTreeSet<i32>>,
}

impl NumberContainers {
    fn new() -> Self {
        Self { hashmap: HashMap::new(), btreemap: HashMap::new(), }
    }

    fn change(&mut self, index: i32, number: i32) {
        if let Some(prev_number) = self.hashmap.remove(&index) && let Some(btreeset) = self.btreemap.get_mut(&prev_number) {
            btreeset.remove(&index);
            if btreeset.is_empty() {
                self.btreemap.remove(&prev_number);
            }
        }

        self.btreemap.entry(number).or_default().insert(index);
        self.hashmap.insert(index, number);
    }

    fn find(&self, number: i32) -> i32 {
        if let Some(btreeset) = self.btreemap.get(&number) {
            *btreeset.first().unwrap()
        } else {
            -1
        }
    }
}

pub fn main() {}
