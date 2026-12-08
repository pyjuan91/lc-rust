impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len() as i64;
        let total: i64 = nums.iter().map(|&x| i64::from(x)).sum();

        nums.iter()
            .scan(0_i64, |prefix, &x| {
                *prefix += i64::from(x);
                Some(*prefix)
            })
            .zip(1..)
            .map(|(prefix, k)| {
                let left: i64 = prefix / k;
                let right: i64 = (total - prefix).checked_div(n - k).unwrap_or(0);
                left.abs_diff(right)
            })
            .enumerate()
            .min_by_key(|&(i, diff)| (diff, i))
            .map_or(0, |(i, _)| i as i32)
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![4, 2, 0];
    println!("{}", Solution::minimum_average_difference(nums));
}
