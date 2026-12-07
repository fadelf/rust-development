# rust-development — Simple Rust CRUD API (Axum + PostgreSQL)

A simple CRUD REST API built with **Rust** (`axum` + `sqlx` + `tokio`) and **PostgreSQL**, listening on port **8082**.

---

## Project Structure

```text
rust-development/
├── .env                 # Local environment configuration (excluded from git)
├── .env.example         # Environment configuration template
├── .gitignore
├── Cargo.toml           # Rust dependencies manifest
├── README.md            # Documentation & step-by-step setup guide
└── src/
    ├── main.rs          # Application entry point, DB connection pool, auto-migration, and router
    ├── models.rs        # Data models (Item, CreateItemRequest, UpdateItemRequest)
    └── handlers.rs      # CRUD endpoint handlers & error handling
```

---

## Getting Started

### 1. Ensure PostgreSQL is Running & Database Exists

Start the local PostgreSQL service (if not already running):
```bash
sudo service postgresql start
```

Create the `rust_user` role and `rust_crud` database:
```bash
sudo -u postgres psql -c "CREATE USER rust_user WITH PASSWORD 'rust_pass' CREATEDB;"
PGPASSWORD=rust_pass psql -h localhost -U rust_user -d postgres -c "CREATE DATABASE rust_crud OWNER rust_user;"
```

### 2. Configure `.env`

Ensure `.env` contains the following configuration (or copy it from `.env.example`):
```env
DATABASE_URL=postgres://rust_user:rust_pass@localhost:5432/rust_crud
PORT=8082
RUST_LOG=rust_crud_api=debug,tower_http=debug
```

### 3. Run the Application

Ensure Cargo is in your `PATH` (if Rust was just installed, run `source "$HOME/.cargo/env"`):
```bash
cargo run
```

On initial startup, the application will:
1. Connect to PostgreSQL.
2. Automatically create the `items` table if it does not exist.
3. Start the HTTP server at `http://0.0.0.0:8082`.

---

## API Endpoints & Testing (`curl`)

### 1. Health Check
```bash
curl http://localhost:8082/health
```

### 2. Create Item (`POST /items`)
```bash
curl -X POST http://localhost:8082/items \
  -H "Content-Type: application/json" \
  -d '{"name": "Laptop", "description": "ThinkPad X1", "quantity": 5}'
```

### 3. Read All Items (`GET /items`)
```bash
curl http://localhost:8082/items
```

### 4. Read Single Item (`GET /items/{id}`)
```bash
curl http://localhost:8082/items/1
```

### 5. Update Item (`PUT /items/{id}`)
```bash
curl -X PUT http://localhost:8082/items/1 \
  -H "Content-Type: application/json" \
  -d '{"name": "Laptop Pro", "quantity": 10}'
```

### 6. Delete Item (`DELETE /items/{id}`)
```bash
curl -X DELETE http://localhost:8082/items/1
```

---

## Step-by-Step Setup from Scratch (Ubuntu/Linux)

Follow these steps to reproduce the project setup from scratch on a new machine:

### Step 1: Install Build Tools & Rust Toolchain
Install `build-essential` (the C linker `cc` and `pkg-config` are required when compiling Rust crates):
```bash
sudo apt update && sudo apt install -y curl build-essential pkg-config
```

Install Rust using `rustup`:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

Verify the installation:
```bash
rustc --version
cargo --version
```

### Step 2: Set Up Local PostgreSQL
Install PostgreSQL (if not already installed) and start the service:
```bash
sudo apt install -y postgresql postgresql-client
sudo service postgresql start
```

Create the `rust_user` role and `rust_crud` database:
```bash
sudo -u postgres psql -c "CREATE USER rust_user WITH PASSWORD 'rust_pass' CREATEDB;"
PGPASSWORD=rust_pass psql -h localhost -U rust_user -d postgres -c "CREATE DATABASE rust_crud OWNER rust_user;"
```

### Step 3: Initialize the Cargo Project
Create the project directory and initialize it with `cargo init`:
```bash
mkdir -p ~/Projects/rust-development
cd ~/Projects/rust-development
cargo init --name rust-crud-api
```

### Step 4: Add Dependencies to `Cargo.toml`
Edit `Cargo.toml` and add the following crates under `[dependencies]`:
```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "chrono"] }
chrono = { version = "0.4", features = ["serde"] }
dotenvy = "0.15"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

### Step 5: Create `.env` and `.gitignore`
Create `.env`:
```env
DATABASE_URL=postgres://rust_user:rust_pass@localhost:5432/rust_crud
PORT=8082
RUST_LOG=rust_crud_api=debug,tower_http=debug
```

Add `.env` and `/target` to `.gitignore`:
```gitignore
/target
.env
```

### Step 6: Implement the Application Code
1. `src/models.rs`: Define the `Item` struct (`#[derive(Debug, Serialize, FromRow)]`), along with `CreateItemRequest` and `UpdateItemRequest` (`#[derive(Debug, Deserialize)]`).
2. `src/handlers.rs`: Implement the `AppError` enum (implementing `IntoResponse`) and async handlers `health_check`, `list_items`, `get_item`, `create_item`, `update_item`, and `delete_item` using `State<PgPool>`.
3. `src/main.rs`: Load `.env` via `dotenvy::dotenv().ok()`, initialize `tracing_subscriber`, create a `PgPoolOptions` connection pool, execute `CREATE TABLE IF NOT EXISTS items (...)`, register the Axum routes (`/health`, `/items`, `/items/{id}`), and bind the server to `0.0.0.0:8082`.

### Step 7: Build and Run
```bash
cargo build
cargo run
```
Once the log displays `Server listening on http://0.0.0.0:8082`, the API is ready and can be tested using `curl` or Postman.
