impl Solution {
    pub fn num_of_subarrays(arr: Vec<i32>, k: i32, threshold: i32) -> i32 {
        let threshold = threshold * k;
        let k = k as usize;
        let mut sum: i32 = arr[..k].iter().sum();
        let mut res = i32::from(sum >= threshold);
        for (&out_item, &in_item) in arr.iter().zip(arr[k..].iter()) {
            sum += in_item - out_item;
            res += i32::from(sum >= threshold);
        }
        res
    }
}

struct Solution;

fn main() {
    let arr: Vec<i32> = vec![2, 2, 2, 2, 5, 5, 5, 8];
    let k: i32 = 3;
    let threshold: i32 = 4;
    println!("{}", Solution::num_of_subarrays(arr, k, threshold));
}
