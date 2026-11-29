#[derive(Debug, Clone)]
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
}

impl ListNode {
    fn new(val: i32) -> Self {
        Self { val, next: None }
    }
}

#[derive(Debug)]
struct FrontMiddleBackQueue {
    head: Option<Box<ListNode>>,
    size: i32,
}

impl FrontMiddleBackQueue {
    fn new() -> Self {
        Self { head: None, size: 0 }
    }

    fn push_front(&mut self, val: i32) {
        let mut node = ListNode::new(val);
        node.next = self.head.clone();
        self.head = Some(Box::new(node));
        self.size += 1;
    }

    fn push_middle(&mut self, val: i32) {
        let m = self.size / 2;
        let mut i = 0;
        let mut head = &mut self.head;
        while i < m {
            i += 1;
            if i < m {
                head = &mut head.as_mut().unwrap().next;
            }
        }

        let mut node = ListNode::new(val);
        if head.is_none() {
            *head = Some(Box::new(node));
        } else if i == 0 {
            node.next = head.clone();
            self.head = Some(Box::new(node));
        } else {
            let next = head.as_mut().unwrap().next.take();
            node.next = next;
            head.as_mut().unwrap().next = Some(Box::new(node));
        }

        self.size += 1;
    }

    fn push_back(&mut self, val: i32) {
        let mut tail = &mut self.head;
        while let Some(node) = tail {
            tail = &mut node.next;
        }

        *tail = Some(Box::new(ListNode::new(val)));
        self.size += 1;
    }

    fn pop_front(&mut self) -> i32 {
        if self.size == 0 { return -1; }
        let val = self.head.as_ref().unwrap().val;

        self.head = self.head.as_mut().unwrap().next.take();
        self.size -= 1;

        val
    }

    fn pop_middle(&mut self) -> i32 {
        if self.size == 0 { return -1; }

        let m = (self.size-1) / 2;
        let mut i = 0;
        let mut head = &mut self.head;
        while i < m {
            i += 1;
            if i < m {
                head = &mut head.as_mut().unwrap().next;
            }
        }

        let val = if i == 0 {
            let val = head.as_ref().unwrap().val;
            *head = head.as_mut().unwrap().next.take();
            val
        } else {
            let mut next = head.as_mut().unwrap().next.take();
            let val = next.as_ref().unwrap().val;
            head.as_mut().unwrap().next = next.as_mut().unwrap().next.take();
            val
        };

        self.size -= 1;
        val
    }

    fn pop_back(&mut self) -> i32 {
        if self.size == 0 { return -1; }

        let mut tail = &mut self.head;
        while tail.as_ref().unwrap().next.is_some() {
            tail = &mut tail.as_mut().unwrap().next;
        }

        let val = tail.as_ref().unwrap().val;
        *tail = None;
        self.size -= 1;

        val
    }
}

pub fn main() {
    let mut front_middle_queue = FrontMiddleBackQueue::new();
    front_middle_queue.push_front(1);
    front_middle_queue.push_back(2);
    front_middle_queue.push_middle(3);
    front_middle_queue.push_middle(4);
    println!("{}", front_middle_queue.pop_front());
    println!("{:?}", front_middle_queue);
    println!("{}", front_middle_queue.pop_middle());
    // println!("{}", front_middle_queue.pop_middle());
    // println!("{}", front_middle_queue.pop_back());
    // println!("{}", front_middle_queue.pop_front());
}
