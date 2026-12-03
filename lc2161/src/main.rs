impl Solution {
    pub fn pivot_array(nums: Vec<i32>, pivot: i32) -> Vec<i32> {
        let mut res = Vec::with_capacity(nums.len());
        res.extend(nums.iter().filter(|&&x| x < pivot));
        res.extend(nums.iter().filter(|&&x| x == pivot));
        res.extend(nums.iter().filter(|&&x| x > pivot));
        res
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![9, 12, 5, 10, 14, 3, 10];
    let pivot: i32 = 10;
    println!("{:?}", Solution::pivot_array(nums, pivot));
}
