use std::collections::HashMap;

impl Solution {
    pub fn get_sneaky_numbers(nums: Vec<i32>) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for num in nums {
            *counts.entry(num).or_insert(0) += 1;
        }
        counts
            .into_iter()
            .filter_map(|(k, v)| (v == 2).then_some(k))
            .collect()
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![0, 1, 1, 0];
    println!("{:?}", Solution::get_sneaky_numbers(nums));
}
