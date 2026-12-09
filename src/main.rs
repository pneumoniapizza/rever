use std::process::Command;

#[derive(Debug)]
struct Commit {
    hash: String,
    author: String,
    date: String,
    message: String,
}

fn fetch_commits(limit: usize) -> Result<Vec<Commit>, String> {
    let output = Command::new("git")
        .arg("log")
        .arg("-n")
        .arg(limit.to_string())
        .arg("--pretty=format:%h|%an|%ar|%s")
        .output()
        .map_err(|e| e.to_string())?;

    if !output.status.success() {
        let err_msg = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git failed: {}", err_msg));
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut commits: Vec<Commit> = Vec::new();

    for line in text.lines() {
        let parts: Vec<&str> = line.split('|').collect();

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

    Ok(commits)
}

fn fetch_commit_diff(hash: &str) -> Result<String, String> {
    let output = Command::new("git")
        .arg("show")
        .arg(hash)
        .output()
        .map_err(|e| e.to_string())?;

    if !output.status.success() {
        let err_msg = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git failed: {}", err_msg));
    }

    let diff = String::from_utf8_lossy(&output.stdout).to_string();

    Ok(diff)
}

fn main() {
    match fetch_commits(5) {
        Ok(commits) => {
            println!("{:#?}", commits);
            if let Some(first) = commits.first() {
                match fetch_commit_diff(&first.hash) {
                    Ok(diff) => println!("{}", diff),
                    Err(err) => eprintln!("Error: {}", err),
                }
            }
        }
        Err(err) => eprintln!("Error: {}", err),
    }
}
