impl Solution {
    fn convert_to_base_string(n: i32, base: i32) -> Vec<i32> {
        let mut dig_seq = Vec::new();
        let mut n = n;
        while n > 0 {
            dig_seq.push(n % base);
            n /= base;
        }
        dig_seq
    }
    fn is_palindromic(seq: Vec<i32>) -> bool {
        seq.iter().eq(seq.iter().rev())
    }
    pub fn is_strictly_palindromic(n: i32) -> bool {
        for base in 2..=n - 2 {
            if !Solution::is_palindromic(Solution::convert_to_base_string(n, base)) {
                return false;
            }
        }
        true
    }
}

struct Solution;

fn main() {
    let n: i32 = 9;
    println!("{}", Solution::is_strictly_palindromic(n));
}
