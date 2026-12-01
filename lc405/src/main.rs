impl Solution {
    pub fn to_hex(num: i32) -> String {
        if num == 0 {
            "0".to_string()
        } else {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            let mut n = num as u32;
            let mut res = Vec::with_capacity(8);

            while n > 0 {
                res.push(HEX[(n & 0xf) as usize]);
                n >>= 4;
            }

            res.reverse();
            String::from_utf8(res).unwrap()
        }
    }
}

struct Solution;

fn main() {
    let num: i32 = -1;
    println!("{:?}", Solution::to_hex(num));
}
