impl Solution {
    pub fn balanced_string(s: String) -> i32 {
        let bytes = s.as_bytes();
        let n = bytes.len();
        let target = n / 4;
        let idx = |b: u8| match b {
            b'Q' => 0,
            b'W' => 1,
            b'E' => 2,
            b'R' => 3,
            _ => unreachable!(),
        };

        let mut outside = [0_usize; 4];
        for &b in bytes {
            outside[idx(b)] += 1;
        }

        if outside.iter().all(|&c| c == target) {
            return 0;
        }

        let mut res = n;
        let mut l = 0;

        for r in 0..n {
            outside[idx(bytes[r])] -= 1;

            while l <= r && outside.iter().all(|&c| c <= target) {
                res = res.min(r - l + 1);
                outside[idx(bytes[l])] += 1;
                l += 1;
            }
        }

        res as i32
    }
}

struct Solution;

fn main() {
    let s: String = "QWER".to_string();
    println!("{}", Solution::balanced_string(s));
}
