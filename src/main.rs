use ::tree::{cli, tree};
use std::path::Path;

fn main() {
    let args = cli::parse_args();
    
    let path = Path::new(&args.path);
    let absolute_path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap().join(path)
    };
    
    let options = tree::TreeOptions {
        all: args.all,
        depth: args.depth,
    };
    
    tree::print_tree(&absolute_path, &options);
}

