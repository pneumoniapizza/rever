use std::process::Command;

#[derive(Debug)]
struct Commit {
    hash: String,
    author: String,
    date: String,
    message: String,
}

fn main() {
    // basic command parser (static)
    let output = Command::new("git")
        .arg("log")
        .arg("-n")
        .arg("3")
        .arg("--pretty=format:%h|%an|%ar|%s")
        .output()
        .unwrap();

    let text = String::from_utf8_lossy(&output.stdout);

    let mut commits: Vec<Commit> = Vec::new();

    for line in text.lines() {
        let parts: Vec<&str> = line
            .split('|')
            .collect();

        if parts.len() == 4 {
            let new_commit = Commit {
                hash: parts[0].to_string(),
                author: parts[1].to_string(),
                date: parts[2].to_string(),
                message: parts[3].to_string(),
            };

            commits.push(new_commit);
        }
    }

    println!("{:#?}", commits);
}
