use std::collections::HashMap;

impl Solution {
    pub fn min_length(nums: Vec<i32>, k: i32) -> i32 {
        let mut res: usize = usize::MAX;
        let mut map: HashMap<i32, u32> = HashMap::new();
        let mut sum: i32 = 0;
        let mut left: Option<usize> = None;

        for (right, &num) in nums.iter().enumerate() {
            *map.entry(num).or_default() += 1;
            if *map.get(&num).unwrap() == 1 {
                sum += num;
            }
            while sum >= k {
                if left == None {
                    left = Some(0);
                }
                *map.entry(nums[left.unwrap()]).or_default() -= 1;
                if *map.get(&nums[left.unwrap()]).unwrap() == 0 {
                    sum -= nums[left.unwrap()];
                }
                left = left.map(|l| l + 1);
            }
            if let Some(l) = left {
                res = res.min(right - l + 2);
            }
        }

        if res == usize::MAX { -1 } else { res as i32 }
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![2, 2, 3, 1];
    let k: i32 = 4;
    println!("{}", Solution::min_length(nums, k));
}
