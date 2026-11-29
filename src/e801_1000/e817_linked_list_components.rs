use std::collections::HashSet;

#[derive(Debug)]
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
}

impl ListNode {
    fn new(val: i32) -> Self {
        Self { val, next: None }
    }
}

fn vec_to_list(nums: Vec<i32>) -> Option<Box<ListNode>> {
    let mut head = None;
    let mut tail = &mut head;

    for num in nums {
        *tail = Some(Box::new(ListNode::new(num)));
        tail = &mut tail.as_mut().unwrap().next;
    }

    head
}

fn num_components(mut head: Option<Box<ListNode>>, nums: Vec<i32>) -> i32 {
    let nums = nums.into_iter().collect::<HashSet<_>>();

    let mut ans = 0;
    let mut found = 0;

    let mut head = head.as_mut();
    while let Some(node) = head {
        if nums.contains(&node.val) {
            found = 1;
        } else {
            ans += found;
            found = 0;
        }
        head = node.next.as_mut();
    }

    ans + found
}

pub fn main() {
    let head = [0,1,2,3].to_vec();
    let nums = [0,1,3].to_vec();
    println!("{}", num_components(vec_to_list(head), nums));
}
