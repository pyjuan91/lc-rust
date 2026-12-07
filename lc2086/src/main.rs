impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let hamsters = hamsters.as_bytes();
        let mut i: usize = 0;
        let mut res: i32 = 0;
        while i < hamsters.len() {
            if hamsters[i] != b'H' {
                i += 1;
                continue;
            }
            if i + 1 < hamsters.len() && hamsters[i + 1] == b'.' {
                res += 1;
                i += 3;
            } else if i > 0 && hamsters[i - 1] == b'.' {
                res += 1;
                i += 1;
            } else {
                return -1;
            }
        }
        res
    }
}

struct Solution;

fn main() {
    let hamsters: String = "H..H".to_string();
    println!("{}", Solution::minimum_buckets(hamsters));
}
