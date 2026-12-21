impl Solution {
    pub fn max_product_pair(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut best: Option<(i32, usize, usize)> = None;
        for (i, &a) in nums.iter().enumerate() {
            for (j, &b) in nums.iter().enumerate() {
                if a + b != target || a <= b {
                    continue;
                }
                let prod = a * b;
                if best.is_none_or(|(best_prod, _, _)| prod > best_prod) {
                    best = Some((prod, i, j));
                }
            }
        }
        match best {
            Some((_, i, j)) => vec![i as i32, j as i32],
            None => vec![-1, -1],
        }
    }
}

struct Solution;

fn main() {
    let nums: Vec<i32> = vec![1, 2, 3, 4];
    let target: i32 = 5;
    println!("{:?}", Solution::max_product_pair(nums, target));
}
