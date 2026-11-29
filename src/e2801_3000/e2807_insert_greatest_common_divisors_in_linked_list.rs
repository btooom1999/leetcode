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

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (b, a%b);
    }

    a
}

fn insert_greatest_common_divisors(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut ans = None;
    let mut tail = &mut ans;
    while head.is_some() {
        let val1 = head.as_ref().unwrap().val;
        head = head.unwrap().next.take();
        *tail = Some(Box::new(ListNode::new(val1)));
        tail = &mut tail.as_mut().unwrap().next;
        if let Some(node) = head.as_ref() {
            *tail = Some(Box::new(ListNode::new(gcd(val1, node.val))));
            tail = &mut tail.as_mut().unwrap().next;
        }
    }

    ans
}

pub fn main() {
    let head = [18,6,10,3].to_vec();
    println!("{:?}", insert_greatest_common_divisors(vec_to_list(head)));
}
