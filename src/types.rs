use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Pending,
    Working,
    Blocked,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Priority {
    High,
    Medium,
    Low,
}

impl Default for Priority {
    fn default() -> Self {
        Priority::Medium
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub description: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub date_created: DateTime<Utc>,
    pub date_started: Option<DateTime<Utc>>,
    pub date_completed: Option<DateTime<Utc>>,
    pub date_due: Option<DateTime<Utc>>,
    pub blocker_reason: Option<String>,
    pub archived: bool,
}

impl Task {
    pub fn new(id: u64, description: String) -> Self {
        Task {
            id,
            description,
            status: TaskStatus::Pending,
            priority: Priority::default(),
            tags: Vec::new(),
            date_created: Utc::now(),
            date_started: None,
            date_completed: None,
            date_due: None,
            blocker_reason: None,
            archived: false,
        }
    }

    pub fn mark_working(&mut self) {
        self.status = TaskStatus::Working;
        if self.date_started.is_none() {
            self.date_started = Some(Utc::now());
        }
    }

    pub fn mark_completed(&mut self) {
        self.status = TaskStatus::Completed;
        self.date_completed = Some(Utc::now());
    }

    pub fn mark_blocked(&mut self, reason: String) {
        self.status = TaskStatus::Blocked;
        self.blocker_reason = Some(reason);
    }

    pub fn unblock(&mut self) {
        self.status = TaskStatus::Pending;
        self.blocker_reason = None;
    }

    pub fn set_priority(&mut self, priority: Priority) {
        self.priority = priority;
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
    }

    pub fn archive(&mut self) {
        self.archived = true;
    }
}