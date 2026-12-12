impl Solution {
    pub fn count_max_or_subsets(nums: Vec<i32>) -> i32 {
        let max_or = nums.iter().fold(0, |acc, &x| acc | x);
        let mut res = 0;
        let n = nums.len();

        for mask in 1..(1 << n) {
            let mut or_value = 0;
            for i in 0..n {
                if (mask & (1 << i)) > 0 {
                    or_value |= nums[i];
                }
            }
            if or_value == max_or {
                res += 1;
            }
        }

        res
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![3, 1];
    println!("{}", Solution::count_max_or_subsets(nums));
}
