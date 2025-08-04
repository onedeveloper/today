mod types;
mod storage;
mod task_manager;
mod display;

use clap::{Parser, Subcommand};
use colored::*;
use std::process;
use task_manager::TaskManager;
use types::Priority;

#[derive(Parser)]
#[command(name = "today")]
#[command(about = "A simple CLI task manager for daily standups")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new task
    Task { description: String },
    /// List all current tasks
    List {
        /// Filter by priority (high, medium, low)
        #[arg(short, long)]
        priority: Option<String>,
        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,
        /// Show only completed tasks
        #[arg(long)]
        completed: bool,
        /// Show only pending tasks
        #[arg(long)]
        pending: bool,
        /// Show only working tasks
        #[arg(long)]
        working: bool,
        /// Show only blocked tasks
        #[arg(long)]
        blocked: bool,
    },
    /// Mark a task as completed
    Done { id: u64 },
    /// Mark a task as currently being worked on
    Working { id: u64 },
    /// Block a task with a reason
    Block { id: u64, reason: String },
    /// Unblock a task
    Unblock { id: u64 },
    /// Generate standup report
    Standup,
    /// Show tasks completed yesterday
    Yesterday,
    /// Show summary of past tasks
    Summary { days: Option<u32> },
    /// Set task priority
    Priority { id: u64, priority: String },
    /// Add tag to task
    Tag { id: u64, tag: String },
    /// Archive old completed tasks
    Archive { days: Option<u32> },
    /// Show weekly summary
    Week,
    /// Show productivity statistics
    Stats,
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run_command(cli.command) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run_command(command: Commands) -> Result<(), Box<dyn std::error::Error>> {
    let mut task_manager = TaskManager::new()?;
    
    match command {
        Commands::Task { description } => {
            let description = description.trim();
            if description.is_empty() {
                println!("{} Task description cannot be empty", "✗".red());
                return Ok(());
            }
            if description.len() > 200 {
                println!("{} Task description too long (max 200 characters)", "✗".red());
                return Ok(());
            }
            let id = task_manager.add_task(description.to_string())?;
            println!("{}", display::format_task_added(id, &description));
        }
        Commands::List { priority, tag, completed, pending, working, blocked } => {
            let mut tasks = if completed {
                task_manager.get_tasks_by_status(types::TaskStatus::Completed)
            } else if pending {
                task_manager.get_tasks_by_status(types::TaskStatus::Pending)
            } else if working {
                task_manager.get_tasks_by_status(types::TaskStatus::Working)
            } else if blocked {
                task_manager.get_tasks_by_status(types::TaskStatus::Blocked)
            } else {
                task_manager.get_active_tasks()
            };

            // Filter by priority if specified
            if let Some(priority_str) = priority {
                let priority_filter = match priority_str.to_lowercase().as_str() {
                    "high" | "h" => Some(Priority::High),
                    "medium" | "med" | "m" => Some(Priority::Medium),
                    "low" | "l" => Some(Priority::Low),
                    _ => {
                        println!("{} Invalid priority filter. Use: high, medium, low", "✗".red());
                        return Ok(());
                    }
                };
                
                if let Some(prio) = priority_filter {
                    tasks.retain(|task| task.priority == prio);
                }
            }

            // Filter by tag if specified
            if let Some(tag_filter) = tag {
                tasks.retain(|task| task.tags.contains(&tag_filter));
            }

            // Sort by priority (High -> Medium -> Low) then by creation date
            tasks.sort_by(|a, b| {
                use types::Priority::*;
                let priority_order = |p: &Priority| match p {
                    High => 0,
                    Medium => 1,
                    Low => 2,
                };
                
                priority_order(&a.priority)
                    .cmp(&priority_order(&b.priority))
                    .then(b.date_created.cmp(&a.date_created))
            });

            println!("{}", display::format_task_list(&tasks));
        }
        Commands::Done { id } => {
            if let Some(task) = task_manager.get_task(id) {
                let description = task.description.clone();
                if task_manager.mark_task_done(id)? {
                    println!("{}", display::format_task_completed(id, &description));
                }
            } else {
                println!("{}", display::format_task_not_found(id));
            }
        }
        Commands::Working { id } => {
            if let Some(task) = task_manager.get_task(id) {
                let description = task.description.clone();
                if task_manager.mark_task_working(id)? {
                    println!("{}", display::format_task_working(id, &description));
                }
            } else {
                println!("{}", display::format_task_not_found(id));
            }
        }
        Commands::Block { id, reason } => {
            let reason = reason.trim();
            if reason.is_empty() {
                println!("{} Block reason cannot be empty", "✗".red());
                return Ok(());
            }
            
            if task_manager.block_task(id, reason.to_string())? {
                println!("{} Task [{}] blocked: {}", "⚠".red(), id, reason);
            } else {
                println!("{}", display::format_task_not_found(id));
            }
        }
        Commands::Unblock { id } => {
            if task_manager.unblock_task(id)? {
                println!("{} Task [{}] unblocked", "✓".green(), id);
            } else {
                println!("{}", display::format_task_not_found(id));
            }
        }
        Commands::Priority { id, priority } => {
            let priority_enum = match priority.to_lowercase().as_str() {
                "high" | "h" => Priority::High,
                "medium" | "med" | "m" => Priority::Medium,
                "low" | "l" => Priority::Low,
                _ => {
                    println!("{} Invalid priority. Use: high, medium, low", "✗".red());
                    return Ok(());
                }
            };
            
            if task_manager.set_task_priority(id, priority_enum)? {
                println!("{} Task [{}] priority set to {}", "✓".green(), id, priority);
            } else {
                println!("{}", display::format_task_not_found(id));
            }
        }
        Commands::Tag { id, tag } => {
            let tag = tag.trim().to_lowercase();
            if tag.is_empty() {
                println!("{} Tag cannot be empty", "✗".red());
                return Ok(());
            }
            if tag.len() > 20 {
                println!("{} Tag too long (max 20 characters)", "✗".red());
                return Ok(());
            }
            if !tag.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                println!("{} Tag can only contain letters, numbers, hyphens, and underscores", "✗".red());
                return Ok(());
            }
            
            if task_manager.add_task_tag(id, tag.clone())? {
                println!("{} Tag '{}' added to task [{}]", "✓".green(), tag, id);
            } else {
                println!("{}", display::format_task_not_found(id));
            }
        }
        Commands::Standup => {
            let yesterday_completed = task_manager.get_yesterday_completed_tasks();
            let today_working = task_manager.get_today_working_tasks();
            let today_priority = task_manager.get_today_pending_high_priority_tasks();
            let blocked = task_manager.get_blocked_tasks();
            let rolling = task_manager.get_rolling_tasks();
            
            let report = display::format_standup_report(
                &yesterday_completed,
                &today_working, 
                &today_priority,
                &blocked,
                &rolling
            );
            print!("{}", report);
        }
        Commands::Yesterday => {
            let yesterday_tasks = task_manager.get_yesterday_completed_tasks();
            print!("{}", display::format_yesterday_tasks(&yesterday_tasks));
        }
        Commands::Summary { days } => {
            let days = days.unwrap_or(7);
            if days == 0 || days > 365 {
                println!("{} Days must be between 1 and 365", "✗".red());
                return Ok(());
            }
            let completed_tasks = task_manager.get_tasks_completed_in_days(days);
            print!("{}", display::format_summary_report(&completed_tasks, days));
        }
        Commands::Archive { days } => {
            let days = days.unwrap_or(30);
            if days > 365 {
                println!("{} Days must be 365 or less", "✗".red());
                return Ok(());
            }
            match task_manager.archive_old_completed_tasks(days) {
                Ok(count) => println!("{}", display::format_archive_result(count, days)),
                Err(e) => println!("{} Failed to archive tasks: {}", "✗".red(), e),
            }
        }
        Commands::Week => {
            let completed_tasks = task_manager.get_tasks_completed_in_days(7);
            print!("{}", display::format_week_report(&completed_tasks));
        }
        Commands::Stats => {
            let stats = task_manager.get_productivity_stats(30);
            print!("{}", display::format_stats_report(&stats));
        }
    }
    
    Ok(())
}
