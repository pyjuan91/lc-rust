impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stk: Vec<u8> = Vec::with_capacity(s.len());
        for &c in s.as_bytes() {
            match stk.last() {
                Some(&t) if matches!(t.abs_diff(c), 1 | 25) => {
                    stk.pop();
                }
                _ => stk.push(c),
            }
        }
        String::from_utf8(stk).unwrap()
    }
}

struct Solution;

fn main() {
    let s: String = "abc".to_string();
    println!("{:?}", Solution::resulting_string(s));
}
