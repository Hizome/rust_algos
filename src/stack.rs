// 使用 Vec 实现一个简单的栈
pub struct Stack<T> {
    elements: Vec<T>,
}

impl<T> Stack<T> {
    // 创建一个空栈
    pub fn new() -> Self {
        Stack {
            elements: Vec::new(),
        }
    }

    // 入栈
    pub fn push(&mut self, val: T) {
        self.elements.push(val);
    }

    // 出栈
    pub fn pop(&mut self) -> Option<T> {
        self.elements.pop()
    }

    // 查看栈顶元素
    pub fn peek(&self) -> Option<&T> {
        self.elements.last()
    }

    // 检查栈是否为空
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    // 获取栈的大小
    pub fn size(&self) -> usize {
        self.elements.len()
    }
}
