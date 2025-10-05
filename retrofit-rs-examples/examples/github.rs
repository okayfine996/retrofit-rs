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

#[derive(Debug, Deserialize)]
struct SearchReposResult {
    total_count: u32,
    items: Vec<RepoSearchItem>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct RepoSearchItem {
    name: String,
    full_name: String,
    stargazers_count: u32,
}

#[derive(Debug, Deserialize)]
struct Issue {
    number: u32,
    title: String,
    state: String,
}

// GitHub API definition using type wrappers
// All APIs are public and require no authentication
#[api("https://api.github.com")]
trait GitHubApi {
    // 1. Using Path<T> wrapper (explicit path parameter)
    #[get("/users/{username}")]
    async fn get_user_explicit(&self, username: Path<String>) -> Result<User>;

    // 2. Using implicit path parameter (without wrapper)
    #[get("/repos/{owner}/{repo}")]
    async fn get_repo_implicit(&self, owner: &str, repo: &str) -> Result<Repo>;

    // 3. Mixed usage: Path wrapper + implicit parameter
    #[get("/repos/{owner}/{repo}")]
    async fn get_repo_mixed(&self, owner: Path<String>, repo: &str) -> Result<Repo>;

    // 4. Using Query<T> wrapper - search users
    #[get("/search/users")]
    async fn search_users(
        &self,
        q: Query<String>,
        per_page: Query<u32>,
    ) -> Result<SearchUsersResult>;

    // 5. Using Query<T> wrapper - search repositories
    #[get("/search/repositories")]
    async fn search_repos(
        &self,
        q: Query<String>,
        sort: Query<String>,
    ) -> Result<SearchReposResult>;

    // 6. Combined usage: Path + Query - list repository issues
    #[get("/repos/{owner}/{repo}/issues")]
    async fn list_issues(
        &self,
        owner: Path<String>,
        repo: Path<String>,
        state: Query<String>,
        per_page: Query<u32>,
    ) -> Result<Vec<Issue>>;

    // 7. List user repositories (using Query)
    #[get("/users/{username}/repos")]
    async fn list_user_repos(
        &self,
        username: Path<String>,
        sort: Query<String>,
        per_page: Query<u32>,
    ) -> Result<Vec<Repo>>;
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("🔧 Retrofit Type Wrappers Example - GitHub Public API\n");
    println!("Demonstrates how to use Path<T> and Query<T> type wrappers");
    println!("All API calls are public and require no authentication\n");
    println!("{}", "=".repeat(60));

    // Create client (add User-Agent header as required by GitHub API)
    let client = retrofit_rs::Retrofit::builder()
        .base_url("https://api.github.com")
        .add_header("User-Agent", "Retrofit-Example/1.0")
        .build()?;
    let api = GitHubApiClient::with_client(client);

    // 1. Explicit Path wrapper - Get user info
    println!("\n1️⃣ Get user info using Path<String> wrapper:");
    println!("   Method signature: fn get_user_explicit(&self, username: Path<String>)");
    let user = api
        .get_user_explicit(Path::new("torvalds".to_string()))
        .await?;
    println!("   👤 User: {}", user.login);
    println!(
        "   📝 Bio: {}",
        user.bio.unwrap_or_else(|| "None".to_string())
    );
    println!("   📦 Public repos: {}", user.public_repos);
    println!("   👥 Followers: {}", user.followers);

    // 2. Implicit path parameter - Get repository info
    println!("\n2️⃣ Get repository info using implicit path parameter:");
    println!("   Method signature: fn get_repo_implicit(&self, owner: &str, repo: &str)");
    let repo = api.get_repo_implicit("rust-lang", "rust").await?;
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

    // 3. Mixed usage - Path + implicit
    println!("\n3️⃣ Mixed usage of Path<T> and implicit parameter:");
    println!("   Method signature: fn get_repo_mixed(&self, owner: Path<String>, repo: &str)");
    let repo = api
        .get_repo_mixed(Path::new("microsoft".to_string()), "vscode")
        .await?;
    println!("   📦 Repository: {}", repo.name);
    println!("   ⭐ Stars: {}", repo.stargazers_count);

    // 4. Query wrapper - Search users
    println!("\n4️⃣ Search users using Query<T> wrapper:");
    println!("   Method signature: fn search_users(&self, q: Query<String>, per_page: Query<u32>)");
    let search = api
        .search_users(
            Query::new("location:china language:rust".to_string()),
            Query::new(5),
        )
        .await?;
    println!("   🔍 Found {} users", search.total_count);
    for (i, item) in search.items.iter().enumerate() {
        println!("      {}. {} ({})", i + 1, item.login, item.user_type);
    }

    // 5. Query wrapper - Search repositories
    println!("\n5️⃣ Search popular Rust repositories using Query<T>:");
    println!("   Method signature: fn search_repos(&self, q: Query<String>, sort: Query<String>)");
    let repos = api
        .search_repos(
            Query::new("language:rust".to_string()),
            Query::new("stars".to_string()),
        )
        .await?;
    println!(
        "   🔍 Found {} repositories (showing top 5):",
        repos.total_count
    );
    for (i, item) in repos.items.iter().take(5).enumerate() {
        println!(
            "      {}. {} (⭐ {})",
            i + 1,
            item.full_name,
            item.stargazers_count
        );
    }

    // 6. Combined usage - Path + Query
    println!("\n6️⃣ Get issues using combined Path<T> + Query<T>:");
    println!("   Method signature: fn list_issues(&self, owner: Path<String>, repo: Path<String>, state: Query<String>, per_page: Query<u32>)");
    let issues = api
        .list_issues(
            Path::new("rust-lang".to_string()),
            Path::new("rust".to_string()),
            Query::new("open".to_string()),
            Query::new(3),
        )
        .await?;
    println!("   📋 Open issues from rust-lang/rust (top 3):");
    for issue in issues {
        println!(
            "      #{} - {} [{}]",
            issue.number, issue.title, issue.state
        );
    }

    // 7. List user repositories
    println!("\n7️⃣ List user repositories:");
    println!("   Method signature: fn list_user_repos(&self, username: Path<String>, sort: Query<String>, per_page: Query<u32>)");
    let repos = api
        .list_user_repos(
            Path::new("octocat".to_string()),
            Query::new("updated".to_string()),
            Query::new(5),
        )
        .await?;
    println!("   📦 Repositories from user octocat (top 5, sorted by update time):");
    for repo in repos {
        println!("      • {} (⭐ {})", repo.name, repo.stargazers_count);
    }

    println!("\n{}", "=".repeat(60));
    println!("✅ All examples completed!\n");

    // Print type wrapper explanations
    println!("📝 Type Wrapper Explanation:");
    println!("   • Path<T>   - Marks path parameters, e.g., /users/{{username}}");
    println!("   • Query<T>  - Marks query parameters, e.g., ?q=rust&sort=stars");
    println!("   • Body<T>   - Marks request body (JSON data for POST/PUT requests)");
    println!("   • Header<T> - Marks HTTP headers");

    println!("\n💡 Advantages:");
    println!("   ✓ Type Safety      - Compile-time checking for all parameter types");
    println!("   ✓ Clarity          - Parameter purpose is immediately clear");
    println!("   ✓ Flexibility      - Can be mixed with implicit parameters");
    println!("   ✓ Zero Runtime Cost - All checks done at compile time");

    println!("\n🌟 Tips:");
    println!("   • For simple cases, use implicit path parameters (name matches placeholder)");
    println!("   • For complex cases, use explicit type wrappers (more clarity)");
    println!("   • Query parameters must use Query<T> wrapper");

    Ok(())
}
