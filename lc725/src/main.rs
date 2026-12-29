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
    pub fn split_list_to_parts(head: Option<Box<ListNode>>, k: i32) -> Vec<Option<Box<ListNode>>> {
        let mut head = head;
        let mut n = 0;
        let mut cur = &head;
        while let Some(node) = cur {
            n += 1;
            cur = &node.next;
        }
        let mut res = Vec::with_capacity(k as usize);
        for i in 0..k {
            let sz = n / k + if i < n % k { 1 } else { 0 };

            let mut cur = &mut head;
            for _ in 0..sz {
                cur = &mut cur.as_mut().unwrap().next;
            }

            let rest = cur.take();
            res.push(head);
            head = rest;
        }
        res
    }
}

struct Solution;

fn main() {
    let head = Some(Box::new(ListNode {
        val: 1,
        next: Some(Box::new(ListNode {
            val: 2,
            next: Some(Box::new(ListNode { val: 3, next: None })),
        })),
    }));
    let res = Solution::split_list_to_parts(head, 5);
    dbg!(res);
}
