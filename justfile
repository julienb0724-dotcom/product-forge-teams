# Product Forge Teams — Development Commands

default:
    @just --list

# Build the teams-adapter crate
build:
    cargo build --release

# Run tests
test:
    cargo test

# Start docker-compose stack
up:
    cd deploy && docker-compose up -d

# Stop stack
down:
    cd deploy && docker-compose down

# View logs
logs:
    cd deploy && docker-compose logs -f

# Check Teams API connectivity
check-teams:
    cargo run --bin teams-check
