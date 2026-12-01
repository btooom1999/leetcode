const MOD: i64 = 1_000_000_007;

fn max_profit(mut inventory: Vec<i32>, orders: i32) -> i32 {
    inventory.sort_unstable_by(|a, b| b.cmp(a));
    inventory.push(0);

    let mut ans: i64 = 0;
    let mut orders = orders as i64;
    let mut c: i64 = 1;

    for i in 0..inventory.len() - 1 {
        let curr = inventory[i] as i64;
        let next = inventory[i + 1] as i64;

        if curr == next {
            c += 1;
            continue;
        }

        let diff = curr - next;
        let max_take = c * diff;

        if orders >= max_take {
            let row_sum = diff * (2 * curr - diff + 1) / 2;
            ans = (ans + (c * (row_sum % MOD)) % MOD) % MOD;
            orders -= max_take;
        } else {
            let q = orders / c;
            let r = orders % c;

            let full_rows = c * ((q * (2 * curr - q + 1) / 2) % MOD);
            let remainder = r * (curr - q);

            ans = (ans + full_rows + remainder) % MOD;
            break;
        }

        c += 1;
    }

    ans as i32
}

pub fn main() {
    let inventory = [497978859,167261111,483575207,591815159].to_vec();
    let orders = 836556809;
    println!("{}", max_profit(inventory, orders));
}
