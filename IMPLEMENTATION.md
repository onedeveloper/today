# Implementation Plan for `today` CLI

This document outlines the step-by-step implementation plan for the `today` task management CLI tool.

## Phase 1: Project Foundation

### 1.1 Initialize Cargo Project
- [ ] Run `cargo init` with proper project structure
- [ ] Add dependencies to `Cargo.toml`:
  - `clap` (CLI argument parsing)
  - `serde` + `serde_json` (JSON serialization)
  - `chrono` (date/time handling)
  - `colored` (terminal colors)
- [ ] Set up basic `main.rs` structure

### 1.2 Core Data Structures
- [ ] Define `Task` struct with all required fields:
  - Unique ID, description, status, priority, tags
  - Date created, started, completed, due
  - Blocker reason, archived flag
- [ ] Define `TaskStatus` enum (pending, working, blocked, completed)
- [ ] Define `Priority` enum (high, medium, low)
- [ ] Implement serialization traits

### 1.3 Storage Foundation
- [ ] Create storage module for JSON operations
- [ ] Implement atomic file writes (temp file + rename)
- [ ] Create home directory structure (`~/.local/data/`)
- [ ] Handle database file creation and loading

## Phase 2: Core Commands

### 2.1 CLI Structure
- [ ] Set up `clap` command structure with subcommands
- [ ] Implement basic argument parsing
- [ ] Create command routing system

### 2.2 Basic Task Operations
- [ ] Implement `today task 'description'` command
  - Generate unique IDs
  - Create new task with metadata
  - Save to storage
- [ ] Implement `today list` command
  - Load tasks from storage
  - Filter for current/active tasks
  - Format output with colors
- [ ] Implement `today done <id>` command
  - Find task by ID
  - Update status and completion date
  - Save changes

### 2.3 Data Persistence
- [ ] Test storage operations
- [ ] Handle edge cases (missing files, corrupt data)
- [ ] Implement error handling and user feedback

## Phase 3: Status Management

### 3.1 Working Status
- [ ] Implement `today working <id>` command
- [ ] Update task status to "working"
- [ ] Set start date when marked as working
- [ ] Handle multiple tasks marked as working

### 3.2 Blocker Management
- [ ] Implement `today block <id> "reason"` command
- [ ] Implement `today unblock <id>` command
- [ ] Store blocker reasons with tasks
- [ ] Display blockers clearly in task lists

### 3.3 Enhanced Display
- [ ] Add color coding for different task statuses
- [ ] Improve task list formatting
- [ ] Show task metadata (dates, priorities, tags)

## Phase 4: Standup Features

### 4.1 Standup Report Generation
- [ ] Implement `today standup` command
- [ ] Generate formatted report with:
  - Yesterday's completed tasks
  - Today's in-progress tasks
  - Current blockers
- [ ] Format output for easy copy/paste to standup

### 4.2 Historical Views
- [ ] Implement `today yesterday` command
- [ ] Filter tasks by completion date
- [ ] Show relevant task details

### 4.3 Rolling Task Logic
- [ ] Implement task rolling behavior
- [ ] Identify incomplete tasks from previous days
- [ ] Automatically include them in "today" views
- [ ] Handle weekend/holiday logic (optional)

## Phase 5: Organization & Reporting

### 5.1 Task Organization
- [ ] Implement `today priority <id> <level>` command
- [ ] Implement `today tag <id> <tag>` command
- [ ] Support multiple tags per task
- [ ] Filter and sort by priority/tags

### 5.2 Advanced Reporting
- [ ] Implement `today summary [days]` command
- [ ] Implement `today week` command for weekly reviews
- [ ] Implement `today stats` command for productivity metrics
- [ ] Calculate completion rates, average task duration, etc.

### 5.3 Maintenance Features
- [ ] Implement `today archive [days]` command
- [ ] Move old completed tasks to archived status
- [ ] Keep active task list manageable
- [ ] Provide options to view archived tasks

### 5.4 Polish and UX
- [ ] Improve error messages and user feedback
- [ ] Add input validation
- [ ] Implement comprehensive help text
- [ ] Add examples and usage tips
- [ ] Performance optimization for large task lists

## Testing Strategy

- [ ] Unit tests for core data structures
- [ ] Integration tests for storage operations
- [ ] Command-line interface tests
- [ ] Error handling tests
- [ ] Cross-platform compatibility tests

## Documentation

- [ ] Complete inline code documentation
- [ ] Update README.md with final usage examples
- [ ] Create troubleshooting guide
- [ ] Add contributing guidelines

## Future Enhancements (Post-MVP)

- Task dependencies and relationships
- Due date reminders
- Integration with external tools (JIRA, GitHub)
- Export formats (CSV, Markdown)
- Task templates and recurring tasks
- Time tracking integration
- Team/shared task lists

---

## Progress Tracking

Use this section to track completion of each phase:

- [ ] Phase 1: Project Foundation
- [ ] Phase 2: Core Commands  
- [ ] Phase 3: Status Management
- [ ] Phase 4: Standup Features
- [ ] Phase 5: Organization & Reporting