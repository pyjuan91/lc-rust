impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        let n = amount as usize;
        let mut dp = vec![u32::MAX; n + 1];
        dp[0] = 0;
        for c in coins.into_iter().map(|c| c as usize) {
            for i in c..=n {
                dp[i] = dp[i].min(dp[i - c].saturating_add(1));
            }
        }
        match dp[n] {
            u32::MAX => -1,
            k => k as i32,
        }
    }
}

struct Solution;

fn main() {
    let coins: Vec<i32> = vec![1, 2, 5];
    let amount: i32 = 11;
    println!("{}", Solution::coin_change(coins, amount));
}
