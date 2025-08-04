use crate::types::{Task, TaskStatus};
use crate::task_manager::ProductivityStats;
use chrono::{DateTime, Datelike, Local, Utc};
use colored::*;

pub fn format_task_list(tasks: &[&Task]) -> String {
    if tasks.is_empty() {
        return "No tasks found.".dimmed().to_string();
    }

    let mut output = String::new();
    
    for task in tasks {
        let status_symbol = match task.status {
            TaskStatus::Pending => "○".white(),
            TaskStatus::Working => "●".yellow(),
            TaskStatus::Blocked => "⚠".red(),
            TaskStatus::Completed => "✓".green(),
        };

        let priority_indicator = match task.priority {
            crate::types::Priority::High => "!".red(),
            crate::types::Priority::Medium => "-".yellow(),
            crate::types::Priority::Low => "·".white(),
        };

        let description = if task.status == TaskStatus::Completed {
            task.description.strikethrough().dimmed()
        } else {
            task.description.normal()
        };

        let date_created = format_date_relative(&task.date_created);
        
        let mut line = format!(
            "{} {} {} {} {}",
            status_symbol,
            format!("[{}]", task.id).cyan(),
            priority_indicator,
            description,
            date_created.dimmed()
        );

        // Add tags if present
        if !task.tags.is_empty() {
            let tags_str = task.tags
                .iter()
                .map(|tag| format!("#{}", tag))
                .collect::<Vec<_>>()
                .join(" ");
            line.push_str(&format!(" {}", tags_str.blue()));
        }

        // Add blocker reason if blocked
        if let Some(reason) = &task.blocker_reason {
            line.push_str(&format!(" (blocked: {})", reason.red()));
        }

        output.push_str(&line);
        output.push('\n');
    }

    output
}

pub fn format_task_added(id: u64, description: &str) -> String {
    format!(
        "{} Task {} added: {}",
        "✓".green(),
        format!("[{}]", id).cyan(),
        description
    )
}

pub fn format_task_completed(id: u64, description: &str) -> String {
    format!(
        "{} Task {} completed: {}",
        "✓".green(),
        format!("[{}]", id).cyan(),
        description.strikethrough()
    )
}

pub fn format_task_working(id: u64, description: &str) -> String {
    format!(
        "{} Now working on task {}: {}",
        "●".yellow(),
        format!("[{}]", id).cyan(),
        description
    )
}

pub fn format_task_not_found(id: u64) -> String {
    format!("{} Task [{}] not found", "✗".red(), id)
}

pub fn format_standup_report(
    yesterday_completed: &[&Task],
    today_working: &[&Task],
    today_priority: &[&Task],
    blocked: &[&Task],
    rolling: &[&Task],
) -> String {
    let mut output = String::new();
    
    // Header
    output.push_str(&format!("{}\n", "=== Daily Standup Report ===".bold().cyan()));
    output.push('\n');
    
    // Yesterday's completed tasks
    output.push_str(&format!("{}\n", "📋 Yesterday - What I completed:".bold().green()));
    if yesterday_completed.is_empty() {
        output.push_str(&format!("   {}\n", "No tasks completed yesterday".dimmed()));
    } else {
        for task in yesterday_completed {
            output.push_str(&format!("   {} {}\n", 
                "✓".green(), 
                task.description
            ));
        }
    }
    output.push('\n');
    
    // Today's plan - working tasks + high priority pending
    output.push_str(&format!("{}\n", "🎯 Today - What I'm working on:".bold().yellow()));
    let mut has_today_items = false;
    
    for task in today_working {
        output.push_str(&format!("   {} {} {}\n", 
            "●".yellow(), 
            task.description,
            "(in progress)".dimmed()
        ));
        has_today_items = true;
    }
    
    for task in today_priority {
        output.push_str(&format!("   {} {} {}\n", 
            "!".red(), 
            task.description,
            "(high priority)".dimmed()
        ));
        has_today_items = true;
    }
    
    if !has_today_items {
        output.push_str(&format!("   {}\n", "No active tasks planned for today".dimmed()));
    }
    output.push('\n');
    
    // Blockers
    output.push_str(&format!("{}\n", "🚫 Blockers - What's preventing progress:".bold().red()));
    if blocked.is_empty() {
        output.push_str(&format!("   {}\n", "No current blockers".dimmed()));
    } else {
        for task in blocked {
            let default_reason = "No reason specified".to_string();
            let reason = task.blocker_reason.as_ref().unwrap_or(&default_reason);
            output.push_str(&format!("   {} {} - {}\n", 
                "⚠".red(), 
                task.description,
                reason.italic()
            ));
        }
    }
    output.push('\n');
    
    // Rolling tasks (tasks from previous days)
    if !rolling.is_empty() {
        output.push_str(&format!("{}\n", "📅 Carrying forward from previous days:".bold().blue()));
        for task in rolling {
            let age = format_date_relative(&task.date_created);
            output.push_str(&format!("   {} {} {}\n", 
                match task.status {
                    TaskStatus::Working => "●".yellow(),
                    TaskStatus::Blocked => "⚠".red(),
                    _ => "○".white(),
                },
                task.description,
                format!("(created {})", age).dimmed()
            ));
        }
        output.push('\n');
    }
    
    output.push_str(&format!("{}\n", "---".dimmed()));
    
    output
}

pub fn format_yesterday_tasks(tasks: &[&Task]) -> String {
    if tasks.is_empty() {
        return format!("{}\n", "No tasks completed yesterday.".dimmed());
    }

    let mut output = String::new();
    output.push_str(&format!("{}\n\n", "Yesterday's Completed Tasks:".bold().green()));
    
    for task in tasks {
        let completed_time = if let Some(date) = &task.date_completed {
            let local_date: DateTime<Local> = date.with_timezone(&Local);
            local_date.format("%H:%M").to_string()
        } else {
            "unknown time".to_string()
        };
        
        output.push_str(&format!("   {} {} {}\n", 
            "✓".green(),
            task.description,
            format!("(completed at {})", completed_time).dimmed()
        ));
    }
    
    output
}

pub fn format_summary_report(completed_tasks: &[&Task], days: u32) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("{}\n\n", 
        format!("Summary Report - Last {} Days", days).bold().cyan()
    ));
    
    if completed_tasks.is_empty() {
        output.push_str(&format!("{}\n", "No tasks completed in this period.".dimmed()));
        return output;
    }
    
    // Group tasks by day
    let mut tasks_by_day: std::collections::HashMap<String, Vec<&Task>> = std::collections::HashMap::new();
    
    for task in completed_tasks {
        if let Some(completed_date) = &task.date_completed {
            let local_date: DateTime<Local> = completed_date.with_timezone(&Local);
            let day_key = local_date.format("%Y-%m-%d").to_string();
            tasks_by_day.entry(day_key).or_insert_with(Vec::new).push(task);
        }
    }
    
    // Sort days in reverse chronological order
    let mut sorted_days: Vec<_> = tasks_by_day.keys().collect();
    sorted_days.sort_by(|a, b| b.cmp(a));
    
    for day in sorted_days {
        let tasks = &tasks_by_day[day];
        let date_obj = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").unwrap();
        let formatted_date = date_obj.format("%A, %B %d").to_string();
        
        output.push_str(&format!("{} ({} tasks)\n", 
            formatted_date.bold().green(),
            tasks.len()
        ));
        
        for task in tasks {
            let completed_time = if let Some(date) = &task.date_completed {
                let local_date: DateTime<Local> = date.with_timezone(&Local);
                local_date.format("%H:%M").to_string()
            } else {
                "??:??".to_string()
            };
            
            output.push_str(&format!("   {} {} {}\n", 
                "✓".green(),
                task.description,
                format!("({})", completed_time).dimmed()
            ));
        }
        output.push('\n');
    }
    
    output.push_str(&format!("Total: {} tasks completed\n", 
        completed_tasks.len().to_string().bold().green()
    ));
    
    output
}

pub fn format_week_report(completed_tasks: &[&Task]) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("{}\n\n", "Weekly Review - Last 7 Days".bold().cyan()));
    
    if completed_tasks.is_empty() {
        output.push_str(&format!("{}\n", "No tasks completed this week.".dimmed()));
        return output;
    }
    
    // Count tasks by day of week
    let mut tasks_by_weekday: std::collections::HashMap<u32, Vec<&Task>> = std::collections::HashMap::new();
    
    for task in completed_tasks {
        if let Some(completed_date) = &task.date_completed {
            let local_date: DateTime<Local> = completed_date.with_timezone(&Local);
            let weekday = local_date.weekday().num_days_from_monday();
            tasks_by_weekday.entry(weekday).or_insert_with(Vec::new).push(task);
        }
    }
    
    let weekdays = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    
    for (i, day_name) in weekdays.iter().enumerate() {
        let empty_vec = vec![];
        let day_tasks = tasks_by_weekday.get(&(i as u32)).unwrap_or(&empty_vec);
        
        if !day_tasks.is_empty() {
            output.push_str(&format!("{}: {} tasks\n", 
                day_name.bold().yellow(),
                day_tasks.len()
            ));
            
            for task in day_tasks {
                output.push_str(&format!("   {} {}\n", "✓".green(), task.description));
            }
            output.push('\n');
        }
    }
    
    // Summary stats
    let total_tasks = completed_tasks.len();
    let avg_per_day = total_tasks as f64 / 7.0;
    
    output.push_str(&format!("📊 {}\n", "Week Summary:".bold()));
    output.push_str(&format!("   Total completed: {}\n", total_tasks.to_string().green()));
    output.push_str(&format!("   Average per day: {:.1}\n", avg_per_day.to_string().cyan()));
    
    output
}

pub fn format_stats_report(stats: &ProductivityStats) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("{}\n\n", 
        format!("Productivity Statistics - Last {} Days", stats.days).bold().cyan()
    ));
    
    // Task counts
    output.push_str(&format!("📋 {}\n", "Task Overview:".bold()));
    output.push_str(&format!("   Tasks completed: {}\n", stats.total_completed.to_string().green()));
    output.push_str(&format!("   Tasks created: {}\n", stats.total_created.to_string().blue()));
    output.push_str(&format!("   Currently active: {}\n", stats.active_tasks.to_string().yellow()));
    output.push_str(&format!("   Currently blocked: {}\n", stats.blocked_tasks.to_string().red()));
    output.push('\n');
    
    // Completion rate
    output.push_str(&format!("📈 {}\n", "Performance Metrics:".bold()));
    output.push_str(&format!("   Completion rate: {:.1}%\n", 
        if stats.completion_rate >= 80.0 {
            format!("{:.1}%", stats.completion_rate).green()
        } else if stats.completion_rate >= 60.0 {
            format!("{:.1}%", stats.completion_rate).yellow()
        } else {
            format!("{:.1}%", stats.completion_rate).red()
        }
    ));
    
    if let Some(avg_hours) = stats.avg_completion_time_hours {
        output.push_str(&format!("   Avg. completion time: {:.1} hours\n", 
            avg_hours.to_string().cyan()
        ));
    }
    
    // Productivity assessment
    output.push('\n');
    output.push_str(&format!("🎯 {}\n", "Assessment:".bold()));
    
    let assessment = if stats.completion_rate >= 90.0 {
        "Excellent productivity! 🚀".green()
    } else if stats.completion_rate >= 75.0 {
        "Good productivity 👍".yellow()
    } else if stats.completion_rate >= 50.0 {
        "Room for improvement 📈".yellow()
    } else {
        "Consider reviewing your task management approach 🤔".red()
    };
    
    output.push_str(&format!("   {}\n", assessment));
    
    output
}

pub fn format_archive_result(archived_count: usize, days: u32) -> String {
    if archived_count == 0 {
        format!("{} No tasks to archive (completed more than {} days ago)", 
            "→".dimmed(), days)
    } else {
        format!("{} Archived {} completed tasks older than {} days", 
            "✓".green(), 
            archived_count.to_string().cyan(),
            days)
    }
}

fn format_date_relative(date: &DateTime<Utc>) -> String {
    let local_date: DateTime<Local> = date.with_timezone(&Local);
    let now = Local::now();
    
    let duration = now.signed_duration_since(local_date);
    
    if duration.num_days() == 0 {
        if duration.num_hours() == 0 {
            if duration.num_minutes() < 1 {
                "just now".to_string()
            } else {
                format!("{}m ago", duration.num_minutes())
            }
        } else {
            format!("{}h ago", duration.num_hours())
        }
    } else if duration.num_days() == 1 {
        "yesterday".to_string()
    } else if duration.num_days() < 7 {
        format!("{}d ago", duration.num_days())
    } else {
        local_date.format("%m/%d").to_string()
    }
}