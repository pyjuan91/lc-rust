impl Solution {
    pub fn minimum_recolors(blocks: String, k: i32) -> i32 {
        let k = k as usize;
        let blocks: Vec<i32> = blocks
            .as_bytes()
            .iter()
            .map(|&c| if c == b'B' { 1 } else { 0 })
            .collect();
        dbg!(&blocks);
        let mut window: i32 = blocks[..k].iter().sum();
        dbg!(&window);
        let mut res = window;
        for (&out_item, &in_item) in blocks.iter().zip(blocks[k..].iter()) {
            window += in_item - out_item;
            res = res.max(window);
            dbg!(&res);
        }
        k as i32 - res
    }
}

struct Solution;

fn main() {
    let blocks: String = "WBBWWBBWBW".to_string();
    let k: i32 = 7;
    println!("{}", Solution::minimum_recolors(blocks, k));
}
