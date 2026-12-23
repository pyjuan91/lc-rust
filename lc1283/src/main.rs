impl Solution {
    pub fn smallest_divisor(nums: Vec<i32>, threshold: i32) -> i32 {
        if nums.iter().map(|&x| i64::from(x)).sum::<i64>() <= i64::from(threshold) {
            return 1;
        }
        let mut left: i32 = 1;
        let mut right: i32 = nums.iter().max().copied().unwrap();
        while left + 1 < right {
            let mid = (right + left) / 2;
            let sum: i64 = nums
                .iter()
                .map(|&x| i64::from(x / mid) + i64::from(x % mid > 0))
                .sum();
            if sum <= i64::from(threshold) {
                right = mid;
            } else {
                left = mid;
            }
        }
        right
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 2, 5, 9];
    let threshold: i32 = 6;
    println!("{}", Solution::smallest_divisor(nums, threshold));
}
