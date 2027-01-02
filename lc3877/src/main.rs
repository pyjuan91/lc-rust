impl Solution {
    pub fn min_removals(nums: Vec<i32>, target: i32) -> i32 {
        const K_MAX: usize = 100000;
        let mut dp: Vec<Option<i32>> = vec![None; K_MAX];
        let mut next_dp: Vec<Option<i32>> = vec![None; K_MAX];
        dp[0] = Some(0);
        for &num in nums.iter() {
            next_dp.copy_from_slice(&dp);
            for (i, &v) in dp.iter().enumerate() {
                if let Some(e) = v {
                    let xor = num as usize ^ i;
                    next_dp[xor] = next_dp[xor].max(Some(e + 1));
                }
            }
            std::mem::swap(&mut dp, &mut next_dp);
        }

        dp[target as usize].map_or(-1, |res| nums.len() as i32 - res)
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 2, 3];
    let target: i32 = 2;
    println!("{}", Solution::min_removals(nums, target));
}
