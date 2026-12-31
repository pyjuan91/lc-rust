impl Solution {
    pub fn max_consecutive_answers(answer_key: String, k: i32) -> i32 {
        let mut res: usize = 0;
        let mut tleft: usize = 0;
        let mut fleft: usize = 0;
        let mut tcnt: usize = 0;
        let mut fcnt: usize = 0;
        let k = k as usize;
        let seq = answer_key.as_bytes();

        for (right, &ch) in seq.iter().enumerate() {
            tcnt += usize::from(ch == b'T');
            fcnt += usize::from(ch == b'F');

            while tcnt + k < right - tleft + 1 {
                tcnt -= usize::from(seq[tleft] == b'T');
                tleft += 1;
            }

            while fcnt + k < right - fleft + 1 {
                fcnt -= usize::from(seq[fleft] == b'F');
                fleft += 1;
            }

            res = res.max(right - tleft + 1);
            res = res.max(right - fleft + 1);
        }

        res as i32
    }
}

struct Solution;

fn main() {
    let answer_key: String = "TTFF".to_string();
    let k: i32 = 2;
    println!("{}", Solution::max_consecutive_answers(answer_key, k));
}
