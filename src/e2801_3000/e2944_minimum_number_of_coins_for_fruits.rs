fn minimum_coins(prices: Vec<i32>) -> i32 {
    let n = prices.len();
    let mut dp = vec![i32::MAX; n];

    for i in 0..n {
        for j in i..(2*(i+1)).min(n) {
            let val = if i == 0 { 0 } else { dp[i-1] };
            dp[j] = dp[j].min(val + prices[i]);
        }
    }

    dp[n-1]
}

pub fn main() {
    let prices = [26,18,6,12,49,7,45,45].to_vec();
    println!("{}", minimum_coins(prices));
}
