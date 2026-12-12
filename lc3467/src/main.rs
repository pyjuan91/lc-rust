impl Solution {
    pub fn transform_array(mut nums: Vec<i32>) -> Vec<i32> {
        let zeros = nums.iter().filter(|&&x| x % 2 == 0).count();
        nums[..zeros].fill(0);
        nums[zeros..].fill(1);
        nums
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![4, 3, 2, 1];
    println!("{:?}", Solution::transform_array(nums));
}
