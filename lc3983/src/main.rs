impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let n = s.len();

        let (mut exact, mut one_change) = (0, 0);
        for c in t.bytes() {
            if one_change == n {
                return true;
            }
            one_change = (one_change + usize::from(s[one_change] == c)).max(exact + 1);
            exact = exact + usize::from(s[exact] == c);
        }

        one_change == n
    }
}

struct Solution;

fn main() {
    let s: String = "plane".to_string();
    let t: String = "apple".to_string();
    println!("{}", Solution::can_make_subsequence(s, t));
}
