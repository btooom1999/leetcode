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

fn delete_middle(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut size = 0;

    let mut tail = head.as_mut();
    while let Some(node) = tail {
        size += 1;
        tail = node.next.as_mut();
    }

    if size == 1 {
        return None;
    }

    let m = size / 2;
    let mut node = &mut head;
    let mut i = 1;
    while i < m {
        i += 1;
        node = &mut node.as_mut().unwrap().next;
    }

    let mut next = node.as_mut().unwrap().next.take();
    node.as_mut().unwrap().next = next.as_mut().unwrap().next.take();

    head
}

pub fn main() {
    let head = [2,1].to_vec();
    println!("{:?}", delete_middle(vec_to_list(head)));
}
