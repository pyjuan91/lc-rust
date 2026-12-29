use std::collections::HashSet;

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

impl Solution {
    pub fn num_components(head: Option<Box<ListNode>>, nums: Vec<i32>) -> i32 {
        let set: HashSet<_> = nums.into_iter().collect();
        let mut res = 0;
        let mut in_component = false;
        let mut cur = head.as_deref();
        while let Some(node) = cur {
            let hit = set.contains(&node.val);
            if hit && !in_component {
                res += 1;
            }
            in_component = hit;
            cur = node.next.as_deref();
        }

        res
    }
}

struct Solution;

fn main() {
    let head = Some(Box::new(ListNode {
        val: 0,
        next: Some(Box::new(ListNode {
            val: 1,
            next: Some(Box::new(ListNode {
                val: 2,
                next: Some(Box::new(ListNode { val: 3, next: None })),
            })),
        })),
    }));
    let nums = vec![0, 1, 3];
    println!("{}", Solution::num_components(head, nums));
}
