use reqwest::Error;
use reqwest::header::USER_AGENT;
use serde::Deserialize;
use tokio;

#[derive(Deserialize, Debug)]
struct User {
    login: String,
    id: u32,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let url = format!(
        "https://api.github.com/repos/{owner}/{repo}/stargazers",
        owner = "rust-lang-nursery",
        repo = "rust-cookbook"
    );
    println!("{url}");

    let client = reqwest::Client::new();

    let response = client
        .get(&url)
        .header(USER_AGENT, "rust web-api-client demo")
        .send()
        .await?;

    let users = response.json::<Vec<User>>().await?;
    let total_users = users.len();
    for user in users {
        println!("User:{} (id: {})", user.login, user.id);
    }
    println!("{total_users}");
    Ok(())
}
