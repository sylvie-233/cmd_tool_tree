//! 命令行接口模块

use clap::Parser;

/// 命令行参数结构体
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// 要显示的目录路径
    #[arg(default_value = ".")]
    pub path: String,
    
    /// 显示隐藏文件和目录
    #[arg(short, long)]
    pub all: bool,
    
    /// 限制显示的深度
    #[arg(short, long, default_value_t = 0)]
    pub depth: u32,
}

/// 解析命令行参数
pub fn parse_args() -> Args {
    Args::parse()
}
