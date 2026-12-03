impl Solution {
    pub fn max_distinct(s: String) -> i32 {
        s.bytes()
            .fold(0u32, |mask, b| mask | (1 << (b - b'a')))
            .count_ones() as i32
    }
}

struct Solution;

fn main() {
    let s: String = "abab".to_string();
    println!("{}", Solution::max_distinct(s));
}
