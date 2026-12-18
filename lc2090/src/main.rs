impl Solution {
    pub fn get_averages(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = (2 * k + 1) as usize;
        if k > nums.len() {
            return vec![-1; nums.len()];
        }
        let mut sum: i64 = nums[..k].iter().map(|&x| i64::from(x)).sum();
        let mut res: Vec<i32> = vec![(sum / k as i64) as i32];

        for (&out_item, &in_item) in nums.iter().zip(nums[k..].iter()) {
            sum += i64::from(in_item - out_item);
            res.push((sum / k as i64) as i32);
        }

        let complement = (nums.len() - res.len()) / 2;
        let complement_vec = vec![-1; complement];

        [
            complement_vec.as_slice(),
            res.as_slice(),
            complement_vec.as_slice(),
        ]
        .concat()
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![7, 4, 3, 9, 1, 8, 5, 2, 6];
    let k: i32 = 3;
    println!("{:?}", Solution::get_averages(nums, k));
}
