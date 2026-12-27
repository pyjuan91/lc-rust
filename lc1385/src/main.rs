impl Solution {
    pub fn find_the_distance_value(arr1: Vec<i32>, arr2: Vec<i32>, d: i32) -> i32 {
        arr1.iter()
            .filter(|&x| arr2.iter().all(|&y| x.abs_diff(y) > d as u32))
            .count() as i32
    }
}

struct Solution;

fn main() {
    let arr1: Vec<i32> = vec![4, 5, 8];
    let arr2: Vec<i32> = vec![10, 9, 1, 8];
    let d: i32 = 2;
    println!("{}", Solution::find_the_distance_value(arr1, arr2, d));
}
