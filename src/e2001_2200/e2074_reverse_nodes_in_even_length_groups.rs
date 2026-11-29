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

fn reverse_even_length_groups(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut ans: Option<Box<ListNode>> = None;
    let mut tail = &mut ans;

    let mut level = 1;
    let mut count = 0;
    let mut groups = vec![];
    let mut group = vec![];
    while let Some(node) = head {
        group.push(node.val);
        count += 1;
        head = node.next;
        if count == level {
            level += 1;
            count = 0;
            groups.push(group.clone());
            group.clear();
        }
    }

    groups.push(group);

    for mut group in groups {
        if group.len() % 2 == 0 {
            group.reverse();
        }

        for num in group {
            *tail = Some(Box::new(ListNode::new(num)));
            tail = &mut tail.as_mut().unwrap().next;
        }
    }

    ans
}

pub fn main() {
    let head = [5,2,6,3,9,1,7,3,8,4].to_vec();
    println!("{:?}", reverse_even_length_groups(vec_to_list(head)));
}
