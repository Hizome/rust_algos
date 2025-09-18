use std::fmt;

// 内部节点结构
struct Node<T> {
    val: T,
    next: Option<Box<Node<T>>>,
}

// 公开的链表结构
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
}

impl<T: Copy + fmt::Display> LinkedList<T> {
    // 创建一个空链表
    pub fn new() -> Self {
        LinkedList { head: None }
    }

    // 在链表头部添加一个元素
    pub fn push(&mut self, val: T) {
        let new_node = Box::new(Node {
            val,
            next: self.head.take(),
        });
        self.head = Some(new_node);
    }

    // 从链表头部弹出一个元素
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.val
        })
    }

    // 查看头部元素
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.val)
    }

    // 反转链表（原地反转）
    pub fn reverse(&mut self) {
        let mut prev = None;
        let mut curr = self.head.take();
        while let Some(mut node) = curr {
            let next_temp = node.next.take();
            node.next = prev.take();
            prev = Some(node);
            curr = next_temp;
        }
        self.head = prev;
    }
}

// 实现 Display trait 以便打印链表
impl<T: fmt::Display> fmt::Display for LinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut current = &self.head;
        let mut result = String::new();
        while let Some(node) = current {
            result.push_str(&format!("{} -> ", node.val));
            current = &node.next;
        }
        result.push_str("None");
        write!(f, "{}", result)
    }
}
