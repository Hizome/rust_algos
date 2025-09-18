// 内部树节点结构
struct TreeNode<T> {
    val: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

// 公开的二叉树结构
pub struct BinaryTree<T> {
    root: Option<Box<TreeNode<T>>>,
}

impl<T> BinaryTree<T> {
    // 创建一个空的二叉树
    pub fn new() -> Self {
        BinaryTree { root: None }
    }
}
