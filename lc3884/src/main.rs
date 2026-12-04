impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let b = s.as_bytes();
        b.iter()
            .zip(b.iter().rev())
            .position(|(x, y)| x == y)
            .map_or(-1, |i| i as i32)
    }
}

struct Solution;

fn main() {
    let s: String = "abcacbd".to_string();
    println!("{}", Solution::first_matching_index(s));
}
