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

fn double_it(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut nums = vec![];
    while let Some(node) = head {
        nums.push(node.val);
        head = node.next;
    }

    let mut extra = 0;
    let mut head = None;
    while !nums.is_empty() || extra > 0 {
        let val = if let Some(num) = nums.pop() {
            let val = num * 2 + extra;
            extra = val / 10;
            val % 10
        } else {
            extra = 0;
            1
        };

        let mut node = ListNode::new(val);
        node.next = head;
        head = Some(Box::new(node));
    }

    head
}

pub fn main() {
    let head = [9,9,9].to_vec();
    println!("{:?}", double_it(vec_to_list(head)));
}
