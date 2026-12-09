mod git;

fn main() {
    match git::fetch_commits(5) {
        Ok(commits) => {
            println!("{:#?}", commits);
            if let Some(first) = commits.first() {
                match git::fetch_commit_diff(&first.hash) {
                    Ok(diff) => println!("{}", diff),
                    Err(err) => eprintln!("Error: {}", err),
                }
            }
        }
        Err(err) => eprintln!("Error: {}", err),
    }
}
