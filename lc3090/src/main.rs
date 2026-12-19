use std::collections::HashMap;

impl Solution {
    pub fn maximum_length_substring(s: String) -> i32 {
        let s = s.as_bytes();
        let mut freq: HashMap<u8, u32> = HashMap::new();
        let mut left: usize = 0;
        let mut res: i32 = 0;
        for (i, &c) in s.iter().enumerate() {
            *freq.entry(c).or_default() += 1;
            while *freq.get(&c).unwrap() == 3 {
                let out = s[left];
                *freq.entry(out).or_default() -= 1;
                left += 1;
            }
            res = res.max((i - left + 1) as i32);
        }
        res
    }
}

struct Solution;

fn main() {
    let s: String = "bcbbbcba".to_string();
    println!("{}", Solution::maximum_length_substring(s));
}
