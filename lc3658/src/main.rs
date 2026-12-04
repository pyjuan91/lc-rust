impl Solution {
    pub fn gcd_of_odd_even_sums(n: i32) -> i32 {
        let mut odd_sum = (1..2*n).step_by(2).sum();
        let mut even_sum = (2..2*n+1).step_by(2).sum();
        while odd_sum != 0 {
            let remainder = even_sum % odd_sum;
            even_sum = odd_sum;
            odd_sum = remainder;
        }
        even_sum
    }
}

struct Solution;

fn main() {
    let n: i32 = 4;
    println!("{}", Solution::gcd_of_odd_even_sums(n));
}
