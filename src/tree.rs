//! 目录树生成模块

use std::fs;
use std::path::Path;

/// 目录树生成选项
pub struct TreeOptions {
    /// 是否显示隐藏文件和目录
    pub all: bool,
    /// 限制显示的深度
    pub depth: u32,
}

impl Default for TreeOptions {
    fn default() -> Self {
        Self {
            all: false,
            depth: 0,
        }
    }
}

/// 生成并打印目录树
pub fn print_tree(path: &Path, options: &TreeOptions) {
    println!("{}", path.display());
    print_directory_tree(path, "", options, 0);
}

/// 递归打印目录树
fn print_directory_tree(path: &Path, prefix: &str, options: &TreeOptions, current_depth: u32) {
    // 检查是否达到最大深度
    if options.depth > 0 && current_depth >= options.depth {
        return;
    }
    
    if let Ok(entries) = fs::read_dir(path) {
        let mut entries: Vec<_> = entries.collect();
        // 排序：目录在前，文件在后，然后按名称排序
        entries.sort_by(|a, b| {
            let a = a.as_ref().unwrap();
            let b = b.as_ref().unwrap();
            let a_is_dir = a.file_type().unwrap().is_dir();
            let b_is_dir = b.file_type().unwrap().is_dir();
            if a_is_dir && !b_is_dir {
                std::cmp::Ordering::Less
            } else if !a_is_dir && b_is_dir {
                std::cmp::Ordering::Greater
            } else {
                let a_file_name = a.file_name();
                let b_file_name = b.file_name();
                let a_name = a_file_name.to_string_lossy();
                let b_name = b_file_name.to_string_lossy();
                a_name.cmp(&b_name)
            }
        });

        for (i, entry) in entries.iter().enumerate() {
            if let Ok(entry) = entry {
                let file_name_os = entry.file_name();
                let file_name = file_name_os.to_string_lossy();
                
                // 检查是否是隐藏文件/目录
                if !options.all && file_name.starts_with(".") {
                    continue;
                }
                
                let is_last = i == entries.len() - 1;
                
                // 打印当前文件/目录
                println!("{}{}── {}", prefix, if is_last { "└" } else { "├" }, file_name);
                
                // 如果是目录，递归打印
                if entry.file_type().unwrap().is_dir() {
                    let new_prefix = format!("{}{}   ", prefix, if is_last { "    " } else { "│   " });
                    print_directory_tree(&entry.path(), &new_prefix, options, current_depth + 1);
                }
            }
        }
    }
}
