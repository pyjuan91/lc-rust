impl Solution {
    pub fn find_max_average(nums: Vec<i32>, k: i32) -> f64 {
        let k = k as usize;
        let mut sum: i64 = nums[..k].iter().map(|&x| i64::from(x)).sum();
        let mut best = sum;

        for (&out_item, &in_item) in nums.iter().zip(nums[k..].iter()) {
            sum += i64::from(in_item - out_item);
            best = best.max(sum);
        }

        best as f64 / k as f64
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 12, -5, -6, 50, 3];
    let k: i32 = 4;
    println!("{}", Solution::find_max_average(nums, k));
}
