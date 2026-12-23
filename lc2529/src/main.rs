impl Solution {
    pub fn maximum_count(nums: Vec<i32>) -> i32 {
        let neg = nums.partition_point(|&x| x < 0);
        let pos = nums.len() - nums.partition_point(|&x| x <= 0);
        neg.max(pos) as i32
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![-2, -1, -1, 1, 2, 3];
    println!("{}", Solution::maximum_count(nums));
}
