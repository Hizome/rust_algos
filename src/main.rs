// 使用我们库中的 LinkedList
use rust_algos::LinkedList;

fn main() {
    // 创建一个新的可变链表
    let mut list = LinkedList::new();

    // 添加一些元素
    list.push(1);
    list.push(2);
    list.push(3);
    list.push(4);

    // 打印原始链表
    println!("Original list: {}", list);

    // 反转链表
    list.reverse();

    // 打印反转后的链表
    println!("Reversed list: {}", list);
}