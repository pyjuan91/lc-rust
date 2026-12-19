use std::collections::HashMap;
use std::collections::hash_map::Entry;
impl Solution {
    pub fn maximum_subarray_sum(nums: Vec<i32>, k: i32) -> i64 {
        let k = k as usize;
        let mut freq: HashMap<i32, u32> = HashMap::new();
        let mut res: i64 = 0;
        let mut sum: i64 = 0;
        for (i, &num) in nums.iter().enumerate() {
            sum += i64::from(num);
            *freq.entry(num).or_default() += 1;

            if i >= k {
                let out = nums[i - k];
                sum -= i64::from(out);
                if let Entry::Occupied(mut e) = freq.entry(out) {
                    *e.get_mut() -= 1;
                    if *e.get() == 0 {
                        e.remove();
                    }
                }
            }

            if freq.len() == k {
                res = res.max(sum)
            }
        }
        res
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 5, 4, 2, 9, 9, 9];
    let k: i32 = 3;
    println!("{}", Solution::maximum_subarray_sum(nums, k));
}
