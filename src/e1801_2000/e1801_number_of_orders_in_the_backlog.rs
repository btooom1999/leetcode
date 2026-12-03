use std::{cmp::Reverse, collections::BinaryHeap};

const MOD: i64 = 1_000_000_007;

fn get_number_of_backlog_orders(orders: Vec<Vec<i32>>) -> i32 {
    let mut sell = BinaryHeap::<(Reverse<i32>, i32)>::new();
    let mut buy = BinaryHeap::<(i32, i32)>::new();

    for order in orders {
        let (price, mut amount, kind) = (order[0], order[1], order[2]);

        if kind == 1 {
            while amount > 0 && buy.peek().is_some_and(|v| v.0 >= price) {
                let (buy_price, buy_amount) = buy.pop().unwrap();
                if buy_price >= price {
                    let min = amount.min(buy_amount);
                    amount -= min;
                    if buy_amount - min > 0 {
                        buy.push((buy_price, buy_amount - min))
                    }
                } else {
                    break;
                }
            }

            if amount > 0 {
                sell.push((Reverse(price), amount));
            }
        } else {
            while amount > 0 && sell.peek().is_some_and(|v| v.0.0 <= price) {
                let (Reverse(sell_price), sell_amount) = sell.pop().unwrap();
                if sell_price <= price {
                    let min = amount.min(sell_amount);
                    amount -= min;
                    if sell_amount - min > 0 {
                        sell.push((Reverse(sell_price), sell_amount - min))
                    }
                } else {
                    break;
                }
            }
            if amount > 0 {
                buy.push((price, amount));
            }
        }
    }

    let mut res = 0;
    for (_, v) in buy {
        res = (res + v as i64) % MOD;
    }

    for (_, v) in sell {
        res = (res + v as i64) % MOD;
    }

    res as i32
}

pub fn main() {
    let orders = [[7,1000000000,1],[15,3,0],[5,999999995,0],[5,1,1]].into_iter().map(Vec::from).collect();
    println!("{}", get_number_of_backlog_orders(orders));
}
