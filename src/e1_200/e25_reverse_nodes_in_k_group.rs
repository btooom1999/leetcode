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

fn reverse_k_group(mut head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
    let mut count = 0;

    let mut tail = head.as_mut();
    while let Some(node) = tail {
        count += 1;
        tail = node.next.as_mut();
    }

    count -= count % k;

    let mut head = head;
    let mut ans = None;
    let mut tail = &mut ans;
    while count > 0 {
        let mut node = None;
        for _ in 0..k {
            let next = head.as_mut().unwrap().next.take();
            head.as_mut().unwrap().next = node;
            node = head;
            head = next;
            count -= 1;
        }

        *tail = node;
        while tail.is_some() {
            tail = &mut tail.as_mut().unwrap().next;
        }
    }

    *tail = head;
    ans
}

pub fn main() {
    let head = [1,2,3,4,5].to_vec();
    let k = 2;
    println!("{:?}", reverse_k_group(vec_to_list(head), k));
}
