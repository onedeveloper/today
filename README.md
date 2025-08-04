# today

A simple CLI task manager designed for daily standups and productivity tracking.

## Overview

`today` helps you track what you're working on and generates clean standup reports. Tasks automatically roll forward if not completed, ensuring nothing gets forgotten.

### Key Features

- **Simple task management**: Add, complete, and track tasks
- **Standup integration**: Generate formatted reports for daily standups
- **Rolling tasks**: Incomplete tasks carry forward to the next day
- **Status tracking**: Mark tasks as working, blocked, or completed
- **Local storage**: All data stays on your machine in JSON format
- **Zero dependencies**: Single binary with no runtime requirements

## Setup (macOS)

### Prerequisites

- macOS Sequoia or later
- Homebrew installed

### Install Rust

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Verify installation
rustc --version
cargo --version
```

Alternatively, if you prefer using Homebrew:

```bash
brew install rust
```

### Build and Install

```bash
# Clone the repository
git clone <repository-url>
cd today

# Build the release binary
cargo build --release

# The binary will be at ./target/release/today
./target/release/today --help

# Optionally, copy to your PATH
cp ./target/release/today /usr/local/bin/
```

## Quick Start

```bash
# Add a task
today task "Review pull request #123"

# List today's tasks  
today list

# Mark a task as currently working
today working 1

# Complete a task
today done 1

# Generate standup report
today standup
```

## Usage Examples

### Daily Workflow
```bash
# Start your day - see what's on your plate
today list

# Start working on something
today working 2

# Add new tasks as they come up
today task "Fix bug in authentication"
today task "Update documentation"

# Mark things done
today done 1

# Generate standup report
today standup
```

### Weekly Review
```bash
# See what you accomplished this week
today week

# Get basic productivity stats
today stats

# Archive old completed tasks
today archive
```

## Data Storage

All data is stored locally in `~/.local/data/today.json`. The file is human-readable JSON, making it easy to backup or manually inspect your task history.

## Development

```bash
# Run in development mode
cargo run -- list

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy
```