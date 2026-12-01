impl Solution {
    pub fn to_hex(num: i32) -> String {
        let mut num = num as i64;
        let digit_map = vec![
            '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
        ];
        if num < 0 {
            num = u32::MAX as i64 + num + 1;
        }
        let mut res = String::new();
        while num > 0 {
            let rem = (num % 16) as usize;
            res.push(digit_map[rem]);
            num /= 16;
        }
        if res.len() == 0 {
            res.push('0');
        }
        res.chars().rev().collect()
    }
}

struct Solution;

fn main() {
    let num: i32 = -1;
    println!("{:?}", Solution::to_hex(num));
}
