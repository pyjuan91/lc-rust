impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let mut left: usize = 0;
        let mut zeros: u32 = 0;
        let mut res: i32 = 0;
        for (right, &num) in nums.iter().enumerate() {
            zeros += u32::from(num == 0);
            while zeros > 1 {
                zeros -= u32::from(nums[left] == 0);
                left += 1;
            }
            res = res.max((right - left) as i32);
        }
        res
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 1, 0, 1];
    println!("{}", Solution::longest_subarray(nums));
}
