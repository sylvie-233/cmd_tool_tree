# Tree Command

一个简单的命令行工具，用于以树状结构显示目录内容。

## 功能特性

- 以树状结构显示目录和文件
- 支持指定目录路径
- 支持显示隐藏文件和目录
- 支持限制显示的深度
- 目录在前，文件在后，按名称排序

## 安装方法

### 前提条件

- Rust 1.70 或更高版本
- Cargo 包管理器

### 安装步骤

1. 克隆仓库

```bash
git clone https://github.com/sylvie-233/cmd_tool_tree.git
cd cmd_tool_tree
```

2. 编译项目

```bash
cargo build --release
```

3. 运行命令

```bash
cargo run
```

或者使用编译好的可执行文件

```bash
./target/release/tree
```

## 使用示例

### 显示当前目录

```bash
tree
```

### 显示指定目录

```bash
tree /path/to/directory
```

### 显示隐藏文件

```bash
tree -a
```

### 限制显示深度

```bash
tree -d 2
```

### 组合使用

```bash
tree -a -d 3 /path/to/directory
```

## 命令行参数

| 参数 | 说明 | 默认值 |
|------|------|--------|
| `<path>` | 要显示的目录路径 | `.` (当前目录) |
| `-a, --all` | 显示隐藏文件和目录 | `false` |
| `-d, --depth <DEPTH>` | 限制显示的深度 | `0` (无限制) |
| `-h, --help` | 显示帮助信息 | - |
| `-V, --version` | 显示版本信息 | - |

## 贡献指南

1. Fork 仓库
2. 创建分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 打开 Pull Request

## 许可证

本项目采用 MIT 许可证 - 详情请查看 [LICENSE](LICENSE) 文件
