impl Solution {
    pub fn read_binary_watch(turned_on: i32) -> Vec<String> {
        let mut res: Vec<_> = Vec::new();
        for hour in 0..12_u32 {
            for minute in 0..60_u32 {
                if hour.count_ones() + minute.count_ones() == turned_on as u32 {
                    res.push(format!("{}:{:02}", hour, minute));
                }
            }
        }
        res
    }
}

struct Solution;

fn main() {
    let turned_on: i32 = 1;
    println!("{:?}", Solution::read_binary_watch(turned_on));
}
