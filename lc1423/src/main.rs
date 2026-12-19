impl Solution {
    pub fn max_score(card_points: Vec<i32>, k: i32) -> i32 {
        let n = card_points.len();
        let k = k as usize;
        let mut window: i32 = card_points[n - k..].iter().sum();
        let mut res: i32 = window;
        for (i, &card) in card_points[..k].iter().enumerate() {
            let out = card_points[n + i - k];
            window += card - out;
            res = res.max(window);
        }
        res
    }
}

struct Solution;

fn main() {
    let card_points: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 1];
    let k: i32 = 3;
    println!("{}", Solution::max_score(card_points, k));
}
