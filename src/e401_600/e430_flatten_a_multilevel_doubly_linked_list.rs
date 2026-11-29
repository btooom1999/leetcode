#[derive(Clone)]
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
    child: Option<Box<ListNode>>,
    prev: Option<*mut ListNode>,
}

impl ListNode {
    fn new(val: i32) -> Self {
        Self { val, next: None, prev: None, child: None }
    }
}

fn dfs(node: &ListNode, tail: &mut Option<Box<ListNode>>) {
    let curr = ListNode::new(node.val);
    *tail = Some(Box::new(curr));
    let tail = &mut tail.as_mut().unwrap().next;

    if let Some(child) = node.child.as_deref() {
        dfs(child, tail);
    }

    if let Some(next) = node.next.as_deref(){
        dfs(next, tail);
    }
}

fn flatten(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut new_head = None;
    let tail = &mut new_head;

    if let Some(node) = head.as_deref() {
        dfs(node, tail);
    }

    new_head
}

pub fn main() {}
