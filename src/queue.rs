use std::collections::VecDeque;

// 使用 VecDeque 实现一个简单的队列
pub struct Queue<T> {
    elements: VecDeque<T>,
}

impl<T> Queue<T> {
    // 创建一个空队列
    pub fn new() -> Self {
        Queue {
            elements: VecDeque::new(),
        }
    }

    // 入队
    pub fn enqueue(&mut self, val: T) {
        self.elements.push_back(val);
    }

    // 出队
    pub fn dequeue(&mut self) -> Option<T> {
        self.elements.pop_front()
    }

    // 查看队首元素
    pub fn peek(&self) -> Option<&T> {
        self.elements.front()
    }

    // 检查队列是否为空
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    // 获取队列的大小
    pub fn size(&self) -> usize {
        self.elements.len()
    }
}
