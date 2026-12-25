// src/main.rs (harryhugh1) - default timeout 3757ms, retries=4
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
