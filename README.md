# Rust Assessment Assignment

This repository contains a Rust backend service built with **Actix Web**, **Diesel**, **PostgreSQL**, and **Redis**.  
It implements CRUD operations for articles with caching, error handling, and pagination.

---

## Environment Variables

Create a `.env` file from `.env.example` and configure the following:

```env
# PostgreSQL database URL
DATABASE_URL=postgres://username:password@localhost/db_name

# Server configuration
HOST=127.0.0.1
PORT=8080

# Redis URL
REDIS_URL=redis://127.0.0.1/

Setup Instructions
1. Clone the repository
git clone https://github.com/Kashishkashyap/rust_assessment.git
cd rust_assessment

2. Install dependencies
cargo build

3. Run database migrations
diesel migration run


This will create the required tables in your PostgreSQL database.

4. Run the application
cargo run


The server will start at:

http://127.0.0.1:8080


API Endpoints
Method	Endpoint	Description
GET	/health	Service health check
GET	/articles	List all articles (supports pagination & caching)
GET	/article/{id}	Get article by ID (cache first, then DB)
POST	/articles	Create a new article (invalidates caches)
PUT	/articles/{id}	Update an article (invalidates caches)
POST	/cache/articles/invalidate	Manually invalidate all article caches
