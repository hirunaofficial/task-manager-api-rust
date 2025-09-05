# Task Manager API - Rust REST API with SQLite

A production-ready REST API built with Rust and SQLite for task management operations.

## Project Overview

Modern task management API that stores data locally using SQLite. Built with Rust for high performance and memory safety.

### Features
- Create, read, update, delete tasks
- SQLite database (zero-config setup)
- JSON API responses
- Async operations with Tokio
- Comprehensive error handling
- Type-safe database queries

### Tech Stack
- **Language**: Rust
- **Web Framework**: Axum
- **Database**: SQLite with SQLx
- **Async Runtime**: Tokio
- **Serialization**: Serde

## Project Structure

```
task-manager-api-rust/
├── Cargo.toml              # Dependencies and project configuration
├── .env                    # Environment variables
├── .env.example           # Example environment configuration
├── .gitignore             # Git ignore rules
├── README.md              # Documentation
├── Dockerfile             # Container configuration
├── tasks.db               # SQLite database (auto-created)
│
├── src/
│   ├── lib.rs             # Library exports
│   ├── main.rs            # Application entry point
│   ├── database/          # Database operations
│   │   ├── mod.rs         # Database module exports
│   │   ├── connection.rs  # Database connection logic
│   │   └── operations.rs  # Database CRUD operations
│   ├── handlers/          # Request handlers
│   │   ├── mod.rs         # Handler module exports
│   │   ├── health.rs      # Health check endpoints
│   │   └── tasks.rs       # Task-related endpoints
│   ├── models/            # Data structures
│   │   ├── mod.rs         # Model module exports
│   │   └── task.rs        # Task models and DTOs
│   └── routes/            # Route definitions
│       └── mod.rs         # Route configuration
│
└── tests/
    └── integration_tests.rs # Integration tests
```

## Architecture

The project follows a clean, modular architecture:

- **Models**: Data structures and DTOs
- **Database**: Connection management and operations
- **Handlers**: Business logic for each endpoint
- **Routes**: HTTP route definitions and middleware
- **Tests**: Integration and unit tests

## API Endpoints

```
GET    /tasks              # Retrieve all tasks
GET    /tasks/:id          # Retrieve task by ID
POST   /tasks              # Create new task
PUT    /tasks/:id          # Update existing task
DELETE /tasks/:id          # Delete task
GET    /health             # Health check endpoint
```

## Task Schema

```json
{
  "id": 1,
  "title": "Build Rust API",
  "description": "Implement REST API with SQLite database",
  "completed": false,
  "created_at": "2024-01-01T10:00:00Z"
}
```

## Quick Start

### Prerequisites
```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Installation & Execution
```bash
# Clone repository
git clone https://github.com/hirunaofficial/task-manager-api-rust.git
cd task-manager-api-rust

# Start the server (database created automatically)
cargo run

# API available at http://localhost:3000
```

### Running Tests
```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_task_creation
```

### Development
```bash
# Check code without building
cargo check

# Format code
cargo fmt

# Run linter
cargo clippy
```

### API Testing

#### Health Check
```bash
curl http://localhost:3000/health
```

#### Create Task
```bash
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Complete project", "description": "Finish the task manager API"}'
```

#### Retrieve All Tasks
```bash
curl http://localhost:3000/tasks
```

#### Retrieve Specific Task
```bash
curl http://localhost:3000/tasks/1
```

#### Update Task
```bash
curl -X PUT http://localhost:3000/tasks/1 \
  -H "Content-Type: application/json" \
  -d '{"title": "Project completed", "description": "Task manager API finished", "completed": true}'
```

#### Delete Task
```bash
curl -X DELETE http://localhost:3000/tasks/1
```

## Configuration

Environment variables (`.env` file):
```bash
DATABASE_URL=sqlite://tasks.db
PORT=3000
RUST_LOG=info
```

## Dependencies

Core dependencies used:
- **axum**: Modern async web framework
- **sqlx**: Async SQL toolkit with compile-time verification
- **tokio**: Async runtime for Rust
- **serde**: Serialization framework
- **chrono**: Date and time handling

## Database Schema

Auto-generated SQLite table structure:

```sql
CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    description TEXT,
    completed BOOLEAN NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

## Example Responses

### Create Task Response
```json
{
  "id": 1,
  "title": "Complete project",
  "description": "Finish the task manager API",
  "completed": false,
  "created_at": "2024-01-01T10:00:00Z"
}
```

### Get All Tasks Response
```json
[
  {
    "id": 1,
    "title": "Complete project",
    "description": "Finish the task manager API",
    "completed": false,
    "created_at": "2024-01-01T10:00:00Z"
  }
]
```

## Deployment

### Docker Deployment
```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/task-manager-api-rust /usr/local/bin/
EXPOSE 3000
CMD ["task-manager-api-rust"]
```

### Build & Run Container
```bash
docker build -t task-manager-api .
docker run -p 3000:3000 task-manager-api
```

## Performance Features

- **Zero-copy deserialization** with Serde
- **Async I/O operations** throughout the stack
- **Connection pooling** with SQLx
- **Compile-time SQL verification** preventing runtime errors
- **Memory safety** guaranteed by Rust

## Future Enhancements

- User authentication with JWT tokens
- Task categories and tagging system
- Due dates with notification system
- Pagination for large datasets
- Advanced filtering and search
- Rate limiting and API versioning
- Comprehensive test suite

## License

This project is licensed under the MIT License. See the LICENSE file for details.

## Contact

- Author: Hiruna Gallage
- Website: [hiruna.dev](https://hiruna.dev)
- Email: [hello@hiruna.dev](mailto:hello@hiruna.dev)