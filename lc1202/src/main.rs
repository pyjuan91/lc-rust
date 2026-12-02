use std::collections::HashMap;

struct DisjointSetUnion {
    n: usize,
    parent: Vec<usize>,
}

impl DisjointSetUnion {
    fn new(n: usize) -> Self {
        Self {
            n: n,
            parent: (0..n as usize).collect(),
        }
    }
    fn get_ancestor(&mut self, x: usize) -> usize {
        if self.parent[x] == x {
            x
        } else {
            let root = self.get_ancestor(self.parent[x]);
            self.parent[x] = root;
            root
        }
    }
    fn unite(&mut self, x: usize, y: usize) {
        let root_x = self.get_ancestor(x);
        let root_y = self.get_ancestor(y);
        self.parent[root_x] = root_y;
    }
    fn get_groups(&mut self) -> Vec<Vec<usize>> {
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..self.n {
            let root = self.get_ancestor(i);
            groups.entry(root).or_default().push(i);
        }
        groups.into_values().collect()
    }
}

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let mut dsu = DisjointSetUnion::new(s.len());
        for pair in pairs {
            dsu.unite(pair[0] as usize, pair[1] as usize);
        }

        let mut s = s.into_bytes();
        let groups = dsu.get_groups();
        for group in groups {
            let mut chars: Vec<u8> = group.iter().map(|&idx| s[idx]).collect();
            chars.sort_unstable();
            for (idx, ch) in group.into_iter().zip(chars) {
                s[idx] = ch;
            }
        }

        String::from_utf8(s).unwrap()
    }
}

struct Solution;

fn main() {
    let s: String = "dcab".to_string();
    let pairs: Vec<Vec<i32>> = vec![vec![0, 3], vec![1, 2]];

    println!("{:?}", Solution::smallest_string_with_swaps(s, pairs));
}
