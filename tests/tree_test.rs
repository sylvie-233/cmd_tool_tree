//! 目录树生成测试

use ::tree::tree;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_tree_options_default() {
    let options = tree::TreeOptions::default();
    assert!(!options.all);
    assert_eq!(options.depth, 0);
}

#[test]
fn test_tree_options_custom() {
    let options = tree::TreeOptions {
        all: true,
        depth: 2,
    };
    assert!(options.all);
    assert_eq!(options.depth, 2);
}

#[test]
fn test_print_tree() {
    // 创建临时目录结构
    let temp_dir = tempdir().unwrap();
    let temp_path = temp_dir.path();
    
    // 创建测试目录结构
    fs::create_dir_all(temp_path.join("dir1")).unwrap();
    fs::create_dir_all(temp_path.join("dir2")).unwrap();
    fs::write(temp_path.join("file1.txt"), "").unwrap();
    fs::write(temp_path.join("file2.txt"), "").unwrap();
    fs::write(temp_path.join("dir1").join("file3.txt"), "").unwrap();
    
    // 测试默认选项
    let options = tree::TreeOptions::default();
    // 这里我们只是测试函数是否能正常运行，不测试输出
    tree::print_tree(temp_path, &options);
    
    // 测试显示隐藏文件
    let options = tree::TreeOptions {
        all: true,
        depth: 0,
    };
    tree::print_tree(temp_path, &options);
    
    // 测试限制深度
    let options = tree::TreeOptions {
        all: false,
        depth: 1,
    };
    tree::print_tree(temp_path, &options);
}
