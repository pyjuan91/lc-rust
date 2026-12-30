use std::collections::HashMap;

impl Solution {
    pub fn max_subarray_length(nums: Vec<i32>, k: i32) -> i32 {
        let mut map: HashMap<i32, i32> = HashMap::new();
        let mut res: usize = 0;
        let mut left: usize = 0;

        for (right, num) in nums.iter().enumerate() {
            *map.entry(*num).or_insert(0) += 1;
            while map.get(num).copied().unwrap_or(0) > k {
                *map.entry(nums[left]).or_default() -= 1;
                left += 1;
            }
            res = res.max(right - left + 1);
        }

        res as i32
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 2, 3, 1, 2, 3, 1, 2];
    let k: i32 = 2;
    println!("{}", Solution::max_subarray_length(nums, k));
}
