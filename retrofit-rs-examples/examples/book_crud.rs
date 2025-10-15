//! Book CRUD Example
//!
//! This example demonstrates a complete CRUD application with BOTH async and sync clients:
//! 1. A simple HTTP server providing Book CRUD APIs
//! 2. An async Retrofit client (using async/await)
//! 3. A blocking/sync Retrofit client (synchronous operations)
//!
//! Run: cargo run -p retrofit-rs-examples --example book_crud --features retrofit-rs/async,retrofit-rs/sync

use retrofit_rs::{api, delete, get, post, put, Body, Path, Query};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use warp::{Filter, Reply};

// Re-export Result for Retrofit client
type Result<T> = retrofit_rs::Result<T>;

// ============================================================================
// Data Models
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Book {
    id: u32,
    title: String,
    author: String,
    isbn: String,
    published_year: u32,
    available: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct CreateBookRequest {
    title: String,
    author: String,
    isbn: String,
    published_year: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct UpdateBookRequest {
    title: Option<String>,
    author: Option<String>,
    isbn: Option<String>,
    published_year: Option<u32>,
    available: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
struct BookListResponse {
    total: usize,
    books: Vec<Book>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    message: Option<String>,
}

// ============================================================================
// In-Memory Database
// ============================================================================

type BookDb = Arc<Mutex<HashMap<u32, Book>>>;

fn create_db() -> BookDb {
    let mut db = HashMap::new();

    // Pre-populate with some books
    db.insert(
        1,
        Book {
            id: 1,
            title: "The Rust Programming Language".to_string(),
            author: "Steve Klabnik and Carol Nichols".to_string(),
            isbn: "978-1718500440".to_string(),
            published_year: 2018,
            available: true,
        },
    );
    db.insert(
        2,
        Book {
            id: 2,
            title: "Programming Rust".to_string(),
            author: "Jim Blandy and Jason Orendorff".to_string(),
            isbn: "978-1492052593".to_string(),
            published_year: 2021,
            available: true,
        },
    );
    db.insert(
        3,
        Book {
            id: 3,
            title: "Rust in Action".to_string(),
            author: "Tim McNamara".to_string(),
            isbn: "978-1617294556".to_string(),
            published_year: 2021,
            available: false,
        },
    );

    Arc::new(Mutex::new(db))
}

// ============================================================================
// HTTP Server Implementation
// ============================================================================

/// GET /books - List all books
async fn list_books_handler(
    db: BookDb,
    query: HashMap<String, String>,
) -> std::result::Result<impl Reply, Infallible> {
    let books_map = db.lock().unwrap();
    let mut books: Vec<Book> = books_map.values().cloned().collect();

    // Filter by author if provided
    if let Some(author) = query.get("author") {
        books.retain(|b| b.author.to_lowercase().contains(&author.to_lowercase()));
    }

    // Filter by available if provided
    if let Some(available_str) = query.get("available") {
        if let Ok(available) = available_str.parse::<bool>() {
            books.retain(|b| b.available == available);
        }
    }

    let response = BookListResponse {
        total: books.len(),
        books,
    };

    Ok(warp::reply::json(&response))
}

/// GET /books/{id} - Get a book by ID
async fn get_book_handler(id: u32, db: BookDb) -> std::result::Result<impl Reply, Infallible> {
    let books = db.lock().unwrap();

    if let Some(book) = books.get(&id) {
        Ok(warp::reply::with_status(
            warp::reply::json(&ApiResponse {
                success: true,
                data: Some(book.clone()),
                message: None,
            }),
            warp::http::StatusCode::OK,
        ))
    } else {
        Ok(warp::reply::with_status(
            warp::reply::json(&ApiResponse::<Book> {
                success: false,
                data: None,
                message: Some(format!("Book with id {} not found", id)),
            }),
            warp::http::StatusCode::NOT_FOUND,
        ))
    }
}

/// POST /books - Create a new book
async fn create_book_handler(
    req: CreateBookRequest,
    db: BookDb,
) -> std::result::Result<impl Reply, Infallible> {
    let mut books = db.lock().unwrap();

    let new_id = books.keys().max().unwrap_or(&0) + 1;
    let new_book = Book {
        id: new_id,
        title: req.title,
        author: req.author,
        isbn: req.isbn,
        published_year: req.published_year,
        available: true,
    };

    books.insert(new_id, new_book.clone());

    Ok(warp::reply::with_status(
        warp::reply::json(&ApiResponse {
            success: true,
            data: Some(new_book),
            message: Some("Book created successfully".to_string()),
        }),
        warp::http::StatusCode::CREATED,
    ))
}

/// PUT /books/{id} - Update a book
async fn update_book_handler(
    id: u32,
    req: UpdateBookRequest,
    db: BookDb,
) -> std::result::Result<impl Reply, Infallible> {
    let mut books = db.lock().unwrap();

    if let Some(book) = books.get_mut(&id) {
        if let Some(title) = req.title {
            book.title = title;
        }
        if let Some(author) = req.author {
            book.author = author;
        }
        if let Some(isbn) = req.isbn {
            book.isbn = isbn;
        }
        if let Some(published_year) = req.published_year {
            book.published_year = published_year;
        }
        if let Some(available) = req.available {
            book.available = available;
        }

        Ok(warp::reply::with_status(
            warp::reply::json(&ApiResponse {
                success: true,
                data: Some(book.clone()),
                message: Some("Book updated successfully".to_string()),
            }),
            warp::http::StatusCode::OK,
        ))
    } else {
        Ok(warp::reply::with_status(
            warp::reply::json(&ApiResponse::<Book> {
                success: false,
                data: None,
                message: Some(format!("Book with id {} not found", id)),
            }),
            warp::http::StatusCode::NOT_FOUND,
        ))
    }
}

/// DELETE /books/{id} - Delete a book
async fn delete_book_handler(id: u32, db: BookDb) -> std::result::Result<impl Reply, Infallible> {
    let mut books = db.lock().unwrap();

    if books.remove(&id).is_some() {
        Ok(warp::reply::with_status(
            warp::reply::json(&ApiResponse::<()> {
                success: true,
                data: None,
                message: Some("Book deleted successfully".to_string()),
            }),
            warp::http::StatusCode::OK,
        ))
    } else {
        Ok(warp::reply::with_status(
            warp::reply::json(&ApiResponse::<()> {
                success: false,
                data: None,
                message: Some(format!("Book with id {} not found", id)),
            }),
            warp::http::StatusCode::NOT_FOUND,
        ))
    }
}

/// Start the HTTP server
async fn start_server(db: BookDb) -> Result<()> {
    let db = warp::any().map(move || db.clone());

    // GET /books
    let list_books = warp::get()
        .and(warp::path("books"))
        .and(warp::path::end())
        .and(db.clone())
        .and(warp::query::<HashMap<String, String>>())
        .and_then(list_books_handler);

    // GET /books/{id}
    let get_book = warp::get()
        .and(warp::path("books"))
        .and(warp::path::param::<u32>())
        .and(warp::path::end())
        .and(db.clone())
        .and_then(get_book_handler);

    // POST /books
    let create_book = warp::post()
        .and(warp::path("books"))
        .and(warp::path::end())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(create_book_handler);

    // PUT /books/{id}
    let update_book = warp::put()
        .and(warp::path("books"))
        .and(warp::path::param::<u32>())
        .and(warp::path::end())
        .and(warp::body::json())
        .and(db.clone())
        .and_then(update_book_handler);

    // DELETE /books/{id}
    let delete_book = warp::delete()
        .and(warp::path("books"))
        .and(warp::path::param::<u32>())
        .and(warp::path::end())
        .and(db.clone())
        .and_then(delete_book_handler);

    let routes = list_books
        .or(get_book)
        .or(create_book)
        .or(update_book)
        .or(delete_book);

    println!("🚀 Book Server started at http://127.0.0.1:3030");
    println!("📚 Endpoints:");
    println!("   GET    /books           - List all books");
    println!("   GET    /books/:id       - Get book by ID");
    println!("   POST   /books           - Create a new book");
    println!("   PUT    /books/:id       - Update a book");
    println!("   DELETE /books/:id       - Delete a book");
    println!();

    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;

    Ok(())
}

// ============================================================================
// Retrofit API Client (Async)
// ============================================================================

#[api("http://127.0.0.1:3030")]
trait BookApi {
    /// List all books
    #[get("/books")]
    async fn list_books(&self) -> Result<BookListResponse>;

    /// List books with filters
    #[get("/books")]
    async fn list_books_filtered(
        &self,
        author: Query<String>,
        available: Query<bool>,
    ) -> Result<BookListResponse>;

    /// Get a book by ID
    #[get("/books/{id}")]
    async fn get_book(&self, id: Path<u32>) -> Result<ApiResponse<Book>>;

    /// Create a new book
    #[post("/books")]
    async fn create_book(&self, book: Body<CreateBookRequest>) -> Result<ApiResponse<Book>>;

    /// Update a book
    #[put("/books/{id}")]
    async fn update_book(
        &self,
        id: Path<u32>,
        updates: Body<UpdateBookRequest>,
    ) -> Result<ApiResponse<Book>>;

    /// Delete a book
    #[delete("/books/{id}")]
    async fn delete_book(&self, id: Path<u32>) -> Result<ApiResponse<()>>;
}

// ============================================================================
// Retrofit API Client (Blocking/Sync)
// ============================================================================

#[api("http://127.0.0.1:3030", blocking)]
trait BookApiBlocking {
    /// List all books
    #[get("/books")]
    fn list_books(&self) -> Result<BookListResponse>;

    /// List books with filters
    #[get("/books")]
    fn list_books_filtered(
        &self,
        author: Query<String>,
        available: Query<bool>,
    ) -> Result<BookListResponse>;

    /// Get a book by ID
    #[get("/books/{id}")]
    fn get_book(&self, id: Path<u32>) -> Result<ApiResponse<Book>>;

    /// Create a new book
    #[post("/books")]
    fn create_book(&self, book: Body<CreateBookRequest>) -> Result<ApiResponse<Book>>;

    /// Update a book
    #[put("/books/{id}")]
    fn update_book(
        &self,
        id: Path<u32>,
        updates: Body<UpdateBookRequest>,
    ) -> Result<ApiResponse<Book>>;
}

// ============================================================================
// Client Demo (Async)
// ============================================================================

async fn run_async_client_demo() -> Result<()> {
    // Wait for server to start
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

    println!("📖 Retrofit Book API Client Demo");
    println!("{}", "=".repeat(70));

    let client = retrofit_rs::Retrofit::builder()
        .base_url("http://127.0.0.1:3030")
        .build()?;
    let api = BookApiClient::with_client(client);

    // 1. List all books
    println!("\n1️⃣ List all books:");
    let books = api.list_books().await?;
    println!("   📚 Total books: {}", books.total);
    for book in &books.books {
        println!(
            "      #{} - \"{}\" by {} ({})",
            book.id, book.title, book.author, book.published_year
        );
    }

    // 2. Get a specific book
    println!("\n2️⃣ Get book by ID (id=1):");
    let response = api.get_book(Path::new(1)).await?;
    if response.success {
        if let Some(book) = response.data {
            println!("   📖 Title: {}", book.title);
            println!("   ✍️  Author: {}", book.author);
            println!("   📘 ISBN: {}", book.isbn);
            println!("   📅 Published: {}", book.published_year);
            println!("   ✅ Available: {}", book.available);
        }
    }

    // 3. Create a new book
    println!("\n3️⃣ Create a new book:");
    let new_book = CreateBookRequest {
        title: "Zero To Production In Rust".to_string(),
        author: "Luca Palmieri".to_string(),
        isbn: "978-0000000000".to_string(),
        published_year: 2022,
    };
    let response = api.create_book(Body::new(new_book)).await?;
    if response.success {
        if let Some(book) = response.data {
            println!("   ✅ Created book with ID: {}", book.id);
            println!("   📖 Title: {}", book.title);
        }
        if let Some(msg) = response.message {
            println!("   💬 Message: {}", msg);
        }
    }

    // 4. List books again to see the new one
    println!("\n4️⃣ List all books (after creation):");
    let books = api.list_books().await?;
    println!("   📚 Total books: {}", books.total);
    for book in &books.books {
        println!("      #{} - \"{}\" by {}", book.id, book.title, book.author);
    }

    // 5. Update a book
    println!("\n5️⃣ Update book (mark book #3 as available):");
    let updates = UpdateBookRequest {
        title: None,
        author: None,
        isbn: None,
        published_year: None,
        available: Some(true),
    };
    let response = api.update_book(Path::new(3), Body::new(updates)).await?;
    if response.success {
        if let Some(book) = response.data {
            println!("   ✅ Updated book #{}", book.id);
            println!("   📖 Title: {}", book.title);
            println!("   ✅ Available: {}", book.available);
        }
    }

    // 6. Filter books by availability
    println!("\n6️⃣ List available books:");
    let books = api
        .list_books_filtered(Query::new("".to_string()), Query::new(true))
        .await?;
    println!("   📚 Available books: {}", books.total);
    for book in &books.books {
        println!("      #{} - \"{}\"", book.id, book.title);
    }

    // 7. Delete a book
    println!("\n7️⃣ Delete book (id=4):");
    let response = api.delete_book(Path::new(4)).await?;
    if response.success {
        println!("   ✅ Book deleted successfully");
        if let Some(msg) = response.message {
            println!("   💬 Message: {}", msg);
        }
    }

    // 8. Final list
    println!("\n8️⃣ Final book list:");
    let books = api.list_books().await?;
    println!("   📚 Total books: {}", books.total);
    for book in &books.books {
        println!(
            "      #{} - \"{}\" by {} [{}]",
            book.id,
            book.title,
            book.author,
            if book.available {
                "Available"
            } else {
                "Borrowed"
            }
        );
    }

    println!("\n{}", "=".repeat(70));
    println!("✅ All async CRUD operations completed successfully!");

    Ok(())
}

// ============================================================================
// Client Demo (Blocking/Sync)
// ============================================================================

fn run_blocking_client_demo() -> Result<()> {
    // Wait for server to start
    std::thread::sleep(std::time::Duration::from_secs(1));

    println!("\n\n");
    println!("🔄 Retrofit Book API Client Demo (Blocking/Sync Mode)");
    println!("{}", "=".repeat(70));

    let client = retrofit_rs::BlockingRetrofit::builder()
        .base_url("http://127.0.0.1:3030")
        .build()?;
    let api = BookApiBlockingClient::with_client(client);

    // 1. List all books
    println!("\n1️⃣ List all books (sync):");
    let books = api.list_books()?;
    println!("   📚 Total books: {}", books.total);
    for book in &books.books {
        println!(
            "      #{} - \"{}\" by {} ({})",
            book.id, book.title, book.author, book.published_year
        );
    }

    // 2. Get a specific book
    println!("\n2️⃣ Get book by ID (id=1, sync):");
    let response = api.get_book(Path::new(1))?;
    if response.success {
        if let Some(book) = response.data {
            println!("   📖 Title: {}", book.title);
            println!("   ✍️  Author: {}", book.author);
            println!("   📘 ISBN: {}", book.isbn);
            println!("   📅 Published: {}", book.published_year);
            println!("   ✅ Available: {}", book.available);
        }
    }

    // 3. Create a new book
    println!("\n3️⃣ Create a new book (sync):");
    let new_book = CreateBookRequest {
        title: "Rust for Rustaceans".to_string(),
        author: "Jon Gjengset".to_string(),
        isbn: "978-1718501850".to_string(),
        published_year: 2021,
    };
    let response = api.create_book(Body::new(new_book))?;
    if response.success {
        if let Some(book) = response.data {
            println!("   ✅ Created book with ID: {}", book.id);
            println!("   📖 Title: {}", book.title);
        }
        if let Some(msg) = response.message {
            println!("   💬 Message: {}", msg);
        }
    }

    // 4. List books again
    println!("\n4️⃣ List all books (after creation, sync):");
    let books = api.list_books()?;
    println!("   📚 Total books: {}", books.total);
    for book in &books.books {
        println!("      #{} - \"{}\" by {}", book.id, book.title, book.author);
    }

    // 5. Update a book
    println!("\n5️⃣ Update book (change title, sync):");
    let updates = UpdateBookRequest {
        title: Some("The Rust Programming Language (2nd Edition)".to_string()),
        author: None,
        isbn: None,
        published_year: None,
        available: None,
    };
    let response = api.update_book(Path::new(1), Body::new(updates))?;
    if response.success {
        if let Some(book) = response.data {
            println!("   ✅ Updated book #{}", book.id);
            println!("   📖 New title: {}", book.title);
        }
    }

    // 6. Filter books by availability
    println!("\n6️⃣ List available books (sync):");
    let books = api.list_books_filtered(Query::new("".to_string()), Query::new(true))?;
    println!("   📚 Available books: {}", books.total);
    for book in &books.books {
        println!("      #{} - \"{}\"", book.id, book.title);
    }

    // 7. Final list
    println!("\n7️⃣ Final book list (sync):");
    let books = api.list_books()?;
    println!("   📚 Total books: {}", books.total);
    for book in &books.books {
        println!(
            "      #{} - \"{}\" by {} [{}]",
            book.id,
            book.title,
            book.author,
            if book.available {
                "Available"
            } else {
                "Borrowed"
            }
        );
    }

    println!("\n{}", "=".repeat(70));
    println!("✅ All blocking/sync CRUD operations completed successfully!");

    Ok(())
}

// ============================================================================
// Main
// ============================================================================

#[tokio::main]
async fn main() -> Result<()> {
    // Create database
    let db = create_db();

    // Start server in background
    let server_db = db.clone();
    tokio::spawn(async move {
        if let Err(e) = start_server(server_db).await {
            eprintln!("Server error: {}", e);
        }
    });

    // Run async client demo
    println!("🚀 Part 1: Async/Await API Demo");
    println!("{}", "━".repeat(70));
    if let Err(e) = run_async_client_demo().await {
        eprintln!("❌ Async client error: {}", e);
        std::process::exit(1);
    }

    // Run blocking client demo in a separate thread to avoid blocking the tokio runtime
    println!("\n\n🚀 Part 2: Blocking/Sync API Demo");
    println!("{}", "━".repeat(70));
    let blocking_handle = std::thread::spawn(|| {
        if let Err(e) = run_blocking_client_demo() {
            eprintln!("❌ Blocking client error: {}", e);
            std::process::exit(1);
        }
    });

    // Wait for blocking demo to complete
    blocking_handle.join().unwrap();

    // Keep server running for a bit to show it's still alive
    println!("\n⏳ Server will continue running for 2 seconds...");
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    println!("👋 Shutting down...");

    Ok(())
}
