use retrofit_rs::{api, get, Path, Query, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct User {
    login: String,
    name: Option<String>,
    bio: Option<String>,
    public_repos: u32,
    followers: u32,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Repo {
    name: String,
    full_name: String,
    description: Option<String>,
    stargazers_count: u32,
    language: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchUsersResult {
    total_count: u32,
    items: Vec<UserSearchItem>,
}

#[derive(Debug, Deserialize)]
struct UserSearchItem {
    login: String,
    #[serde(rename = "type")]
    user_type: String,
}

// GitHub API definition using blocking (synchronous) mode
// Note: No 'async' keyword on trait methods
#[api("https://api.github.com", blocking)]
trait GitHubApi {
    // 1. Using Path<T> wrapper (explicit path parameter)
    #[get("/users/{username}")]
    fn get_user_explicit(&self, username: Path<String>) -> Result<User>;

    // 2. Using implicit path parameter (without wrapper)
    #[get("/repos/{owner}/{repo}")]
    fn get_repo_implicit(&self, owner: &str, repo: &str) -> Result<Repo>;

    // 3. Using Query<T> wrapper - search users
    #[get("/search/users")]
    fn search_users(&self, q: Query<String>, per_page: Query<u32>) -> Result<SearchUsersResult>;
}

fn main() -> Result<()> {
    println!("🔧 Retrofit Blocking API Example - GitHub Public API\n");
    println!("Demonstrates synchronous (blocking) API without async/await");
    println!("All API calls are public and require no authentication\n");
    println!("{}", "=".repeat(60));

    // Create blocking client (add User-Agent header as required by GitHub API)
    let client = retrofit_rs::blocking::BlockingRetrofit::builder()
        .base_url("https://api.github.com")
        .add_header("User-Agent", "Retrofit-Example/1.0")
        .build()?;
    let api = GitHubApiClient::with_client(client);

    // 1. Get user info (blocking, no .await needed)
    println!("\n1️⃣ Get user info using blocking API:");
    println!("   Method signature: fn get_user_explicit(&self, username: Path<String>)");
    let user = api.get_user_explicit(Path::new("torvalds".to_string()))?;
    println!("   👤 User: {}", user.login);
    println!(
        "   📝 Bio: {}",
        user.bio.unwrap_or_else(|| "None".to_string())
    );
    println!("   📦 Public repos: {}", user.public_repos);
    println!("   👥 Followers: {}", user.followers);

    // 2. Get repository info (blocking)
    println!("\n2️⃣ Get repository info using blocking API:");
    println!("   Method signature: fn get_repo_implicit(&self, owner: &str, repo: &str)");
    let repo = api.get_repo_implicit("rust-lang", "rust")?;
    println!("   📦 Repository: {}", repo.full_name);
    println!(
        "   📝 Description: {}",
        repo.description.unwrap_or_else(|| "None".to_string())
    );
    println!("   ⭐ Stars: {}", repo.stargazers_count);
    println!(
        "   💻 Language: {}",
        repo.language.unwrap_or_else(|| "Unknown".to_string())
    );

    // 3. Search users (blocking)
    println!("\n3️⃣ Search users using blocking API:");
    println!("   Method signature: fn search_users(&self, q: Query<String>, per_page: Query<u32>)");
    let search = api.search_users(
        Query::new("location:china language:rust".to_string()),
        Query::new(5),
    )?;
    println!("   🔍 Found {} users", search.total_count);
    for (i, item) in search.items.iter().enumerate() {
        println!("      {}. {} ({})", i + 1, item.login, item.user_type);
    }

    println!("\n{}", "=".repeat(60));
    println!("✅ All examples completed!\n");

    println!("📝 Blocking API Benefits:");
    println!("   ✓ No async/await needed       - Simpler code for simple tasks");
    println!("   ✓ No tokio runtime required   - Smaller binary size");
    println!("   ✓ Familiar synchronous style  - Easy to understand");
    println!("   ✓ Perfect for CLI tools       - Scripts and utilities");

    println!("\n💡 When to use Blocking API:");
    println!("   • CLI tools and scripts");
    println!("   • Simple HTTP clients that don't need concurrency");
    println!("   • Testing and prototyping");
    println!("   • Legacy code integration");

    println!("\n💡 When to use Async API:");
    println!("   • Web servers handling multiple requests");
    println!("   • Applications requiring high concurrency");
    println!("   • Real-time systems");
    println!("   • IO-intensive workloads");

    Ok(())
}
