use std::process::Command;

fn main() {
    // basic command parser (static)
    let output = Command::new("git")
        .arg("log")
        .arg("-n")
        .arg("3")
        .output()
        .unwrap();

    let text = String::from_utf8_lossy(&output.stdout);
    println!("{}", text);
}
