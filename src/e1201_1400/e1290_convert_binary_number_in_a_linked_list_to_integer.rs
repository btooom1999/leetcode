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

fn get_decimal_value(mut head: Option<Box<ListNode>>) -> i32 {
    let mut ans = 0;

    while let Some(node) = head {
        ans = ans << 1 | node.val;
        head = node.next;
    }

    ans
}

pub fn main() {
    let head = [1,0,1].to_vec();
    println!("{}", get_decimal_value(vec_to_list(head)));
}
