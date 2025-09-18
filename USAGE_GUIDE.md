# 如何使用 `rust_algos` 项目编写、编译和运行新算法

本文档将指导您如何利用这个项目模板来编写和测试您的算法。

## 项目结构简介

- `src/`: 存放所有可复用的数据结构代码。
  - `lib.rs`: 声明并导出所有模块，使其在您的算法文件中可用。
  - `linked_list.rs`, `queue.rs`, etc.: 各个数据结构的具体实现。
- `examples/`: **（推荐）** 存放您编写的各个独立的算法文件。每个 `.rs` 文件都是一个可以单独运行的小程序。
- `src/main.rs`: 一个默认的可执行文件，适合快速、临时的测试。

---

## 方法一：在 `examples` 目录中添加新算法（推荐）

这是最推荐的方法，因为它可以让您的每个算法解法都保持独立和整洁。

### 步骤 1: 创建新的算法文件

在 `/home/harry/harry/algo/rust_algos/examples` 目录下创建一个新的 `.rs` 文件。文件名最好能描述算法的名称，例如 `two_sum.rs` 或 `reverse_string.rs`。

每个文件都应该包含一个 `main` 函数，作为程序的入口点。

```rust
// examples/my_new_algorithm.rs

// 从您的库中导入所需的数据结构
use rust_algos::LinkedList;

fn main() {
    println!("--- Running My New Algorithm ---");

    // 在这里使用数据结构并实现您的算法
    let mut list = LinkedList::new();
    list.push(10);
    list.push(20);

    println!("My list: {}", list);
    
    // ... 您的算法逻辑 ...
}
```

### 步骤 2: 编译和运行指定的算法文件

要运行 `examples` 目录下的特定文件，您需要使用 `cargo run --example <文件名>` 命令（注意，文件名不包含 `.rs` 后缀）。

**命令格式:**
```bash
# 进入项目根目录
cd /home/harry/harry/algo/rust_algos

# 运行示例文件
cargo run --example <文件名_不带.rs>
```

**具体示例:**
我们已经创建了 `examples/two_sum.rs`。要运行它，请执行：
```bash
cd /home/harry/harry/algo/rust_algos
cargo run --example two_sum
```

---

## 方法二：直接修改 `src/main.rs`（适合快速测试）

如果您只是想快速测试一小段代码，可以直接修改 `src/main.rs`。

### 步骤 1: 编辑 `src/main.rs`

打开 `/home/harry/harry/algo/rust_algos/src/main.rs` 文件，将其中的内容替换为您的新算法代码。

### 步骤 2: 编译和运行

当您直接运行 `cargo run` 而不带 `--example` 参数时，Cargo 会默认编译并执行 `src/main.rs`。

```bash
# 进入项目根目录
cd /home/harry/harry/algo/rust_algos

# 这将运行 src/main.rs
cargo run
```

## 总结

- **推荐方式**: 在 `examples/` 目录下为每个算法创建单独的文件，并使用 `cargo run --example <文件名>` 来运行。
- **快速测试**: 直接修改 `src/main.rs` 并使用 `cargo run`。

现在您可以开始编写您的算法了！
