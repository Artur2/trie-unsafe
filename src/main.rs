use mimalloc::MiMalloc;

pub mod node;
pub mod trie;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    println!("Hello, world!");
}
