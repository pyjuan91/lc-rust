struct UglyParams {
    a: i64,
    b: i64,
    c: i64,
    lca_ab: i64,
    lca_bc: i64,
    lca_ac: i64,
    lca_abc: i64,
}

impl UglyParams {
    pub fn new(a: i64, b: i64, c: i64) -> Self {
        let lca_ab = Self::lca(a, b);
        let lca_bc = Self::lca(b, c);
        let lca_ac = Self::lca(a, c);
        let lca_abc = Self::lca(lca_ab, c);
        Self {
            a: a,
            b: b,
            c: c,
            lca_ab: lca_ab,
            lca_bc: lca_bc,
            lca_ac: lca_ac,
            lca_abc: lca_abc,
        }
    }
    fn gcd(mut a: i64, mut b: i64) -> i64 {
        while b != 0 {
            let temp = b;
            b = a % b;
            a = temp;
        }
        a
    }
    fn lca(a: i64, b: i64) -> i64 {
        if a == 0 || b == 0 {
            0_i64
        } else {
            (a / Self::gcd(a, b)) * b
        }
    }
    fn count(&self, x: i64) -> i64 {
        (x / self.a) + (x / self.b) + (x / self.c)
            - (x / self.lca_ab)
            - (x / self.lca_bc)
            - (x / self.lca_ac)
            + (x / self.lca_abc)
    }
    fn nth_ugly_number(&self, n: i64) -> i32 {
        let mut left: i64 = 0;
        let mut right: i64 = i64::MAX;
        while left + 1 < right {
            let mid: i64 = (left + right) / 2;
            if Self::count(&self, mid) >= n {
                right = mid;
            } else {
                left = mid;
            }
        }
        right as i32
    }
}

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let ugly_params = UglyParams::new(a as i64, b as i64, c as i64);
        ugly_params.nth_ugly_number(n as i64)
    }
}

struct Solution;

fn main() {
    let n: i32 = 3;
    let a: i32 = 2;
    let b: i32 = 3;
    let c: i32 = 5;
    println!("{}", Solution::nth_ugly_number(n, a, b, c));
}
