impl Solution {
    pub fn equal_substring(s: String, t: String, max_cost: i32) -> i32 {
        let mut cost: i32 = 0;
        let mut res: i32 = 0;
        let mut left: usize = 0;
        let s = s.as_bytes();
        let t = t.as_bytes();
        for ((right, &sc), &tc) in s.iter().enumerate().zip(t.iter()) {
            cost += i32::from(tc.abs_diff(sc));
            while cost > max_cost {
                cost -= i32::from(s[left].abs_diff(t[left]));
                left += 1;
            }
            res = res.max((right - left + 1) as i32);
        }
        res
    }
}

struct Solution;

fn main() {
    let s: String = "abcd".to_string();
    let t: String = "bcdf".to_string();
    let max_cost: i32 = 3;
    println!("{}", Solution::equal_substring(s, t, max_cost));
}
