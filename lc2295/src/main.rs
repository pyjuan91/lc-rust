use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut pos: HashMap<i32, usize> = nums.iter().enumerate().map(|(i, &x)| (x, i)).collect();
        for operation in &operations {
            let (from, to) = (operation[0], operation[1]);
            let i = pos.remove(&from).unwrap();
            nums[i] = to;
            pos.insert(to, i);
        }
        nums
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 2];
    let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![2, 1], vec![3, 2]];
    println!("{:?}", Solution::array_change(nums, operations));
}
