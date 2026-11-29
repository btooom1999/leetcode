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

fn spiral_matrix(m: i32, n: i32, mut head: Option<Box<ListNode>>) -> Vec<Vec<i32>> {
    let mut m = m as usize;
    let mut n = n as usize;
    let mut i = 0;
    let mut j = 0;

    let mut res = vec![vec![-1; n]; m];

    while head.is_some() {
        for j in j..n {
            if let Some(node) = head {
                res[i][j] = node.val;
                head = node.next;
            } else {
                break;
            }
        }
        i += 1;

        for i in i..m {
            if let Some(node) = head {
                res[i][n-1] = node.val;
                head = node.next;
            } else {
                break;
            }
        }
        n -= 1;

        for j in (j..n).rev() {
            if let Some(node) = head {
                res[m-1][j] = node.val;
                head = node.next;
            } else {
                break;
            }
        }
        m -= 1;

        for i in (i..m).rev() {
            if let Some(node) = head {
                res[i][j] = node.val;
                head = node.next;
            } else {
                break;
            }
        }
        j += 1;
    }

    for test in &res {
        println!("{:?}", test);
    }

    res
}

pub fn main() {
    let m = 3;
    let n = 5;
    let head = [3,0,2,6,8,1,7,9,4,2,5,5,0].to_vec();
    println!("{:?}", spiral_matrix(m, n, vec_to_list(head)));
}
