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

fn remove_zero_sum_sublists(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut hashset = HashSet::from([(0)]);
    let mut stack = vec![];

    let mut sum = 0;
    let mut head = head;
    while let Some(node) = head {
        sum += node.val;

        if node.val != 0 {
            if hashset.contains(&sum) {
                let mut temp = sum - node.val;
                while let Some(last) = stack.pop() {
                    hashset.remove(&temp);
                    temp -= last;

                    if temp == sum {
                        break;
                    }
                }

                sum = temp;
            } else {
                stack.push(node.val);
                hashset.insert(sum);
            }
        }

        head = node.next;
    }

    let mut head = None;
    let mut tail = &mut head;

    for num in stack {
        *tail = Some(Box::new(ListNode::new(num)));
        tail = &mut tail.as_mut().unwrap().next;
    }

    head
}

pub fn main() {
    let head = vec![1,2,3,-3,-2,10,2,3,-3,-2];
    println!("{:?}", remove_zero_sum_sublists(vec_to_list(head)));
}
