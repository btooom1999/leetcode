use std::collections::BTreeMap;

struct StockPrice {
    timestamps: BTreeMap<i32, i32>,
    prices: BTreeMap<i32, i32>,
}

impl StockPrice {
    fn new() -> Self {
        Self {
            timestamps: BTreeMap::new(),
            prices: BTreeMap::new(),
        }
    }

    fn update(&mut self, timestamp: i32, price: i32) {
        if let Some(price) = self.timestamps.remove(&timestamp) {
            let val = self.prices.entry(price).or_default();
            *val -= 1;
            if *val == 0 {
                self.prices.remove(&price);
            }
        }

        self.timestamps.insert(timestamp, price);
        *self.prices.entry(price).or_default() += 1;
    }

    fn current(&self) -> i32 {
        *self.timestamps.last_key_value().unwrap().1
    }

    fn maximum(&self) -> i32 {
        *self.prices.last_key_value().unwrap().0
    }

    fn minimum(&self) -> i32 {
        *self.prices.first_key_value().unwrap().0
    }
}

pub fn main() {}
