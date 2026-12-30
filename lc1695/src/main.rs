use std::collections::HashSet;

impl Solution {
    pub fn maximum_unique_subarray(nums: Vec<i32>) -> i32 {
        let mut set: HashSet<i32> = HashSet::new();
        let mut res = 0;
        let mut sum = 0;
        let mut left = 0;

        for num in nums.iter() {
            while set.contains(num) {
                set.remove(&nums[left]);
                sum -= &nums[left];
                left += 1;
            }
            sum += num;
            set.insert(*num);
            res = res.max(sum);
        }

        res
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![4, 2, 4, 5, 6];
    println!("{}", Solution::maximum_unique_subarray(nums));
}
