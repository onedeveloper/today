use crate::storage::{StorageError, TaskStorage};
use crate::types::{Priority, Task, TaskStatus};
use chrono::{DateTime, Local, Utc, TimeZone};
use std::collections::HashMap;

#[derive(Debug)]
pub struct ProductivityStats {
    pub days: u32,
    pub total_completed: usize,
    pub total_created: usize,
    pub active_tasks: usize,
    pub blocked_tasks: usize,
    pub completion_rate: f64,
    pub avg_completion_time_hours: Option<f64>,
}

pub struct TaskManager {
    storage: TaskStorage,
    tasks: HashMap<u64, Task>,
    next_id: u64,
}

impl TaskManager {
    pub fn new() -> Result<Self, StorageError> {
        let storage = TaskStorage::new()?;
        let tasks = storage.load_tasks()?;
        
        // Find the next available ID
        let next_id = tasks.keys().max().unwrap_or(&0) + 1;
        
        Ok(TaskManager {
            storage,
            tasks,
            next_id,
        })
    }

    pub fn add_task(&mut self, description: String) -> Result<u64, StorageError> {
        let id = self.next_id;
        let task = Task::new(id, description);
        
        self.tasks.insert(id, task);
        self.next_id += 1;
        
        self.save()?;
        Ok(id)
    }

    pub fn get_task(&self, id: u64) -> Option<&Task> {
        self.tasks.get(&id)
    }

    pub fn get_task_mut(&mut self, id: u64) -> Option<&mut Task> {
        self.tasks.get_mut(&id)
    }

    pub fn mark_task_done(&mut self, id: u64) -> Result<bool, StorageError> {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.mark_completed();
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn mark_task_working(&mut self, id: u64) -> Result<bool, StorageError> {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.mark_working();
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn block_task(&mut self, id: u64, reason: String) -> Result<bool, StorageError> {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.mark_blocked(reason);
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn unblock_task(&mut self, id: u64) -> Result<bool, StorageError> {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.unblock();
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn set_task_priority(&mut self, id: u64, priority: Priority) -> Result<bool, StorageError> {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.set_priority(priority);
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn add_task_tag(&mut self, id: u64, tag: String) -> Result<bool, StorageError> {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.add_tag(tag);
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn get_active_tasks(&self) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| !task.archived)
            .collect()
    }

    pub fn get_tasks_by_status(&self, status: TaskStatus) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| !task.archived && task.status == status)
            .collect()
    }

    pub fn get_yesterday_completed_tasks(&self) -> Vec<&Task> {
        let now = Local::now();
        let yesterday_start = now.date_naive().pred_opt().unwrap().and_hms_opt(0, 0, 0).unwrap();
        let yesterday_end = now.date_naive().pred_opt().unwrap().and_hms_opt(23, 59, 59).unwrap();
        
        let yesterday_start_utc = Local.from_local_datetime(&yesterday_start).unwrap().with_timezone(&Utc);
        let yesterday_end_utc = Local.from_local_datetime(&yesterday_end).unwrap().with_timezone(&Utc);

        self.tasks
            .values()
            .filter(|task| {
                if let Some(completed_date) = &task.date_completed {
                    completed_date >= &yesterday_start_utc && completed_date <= &yesterday_end_utc
                } else {
                    false
                }
            })
            .collect()
    }

    pub fn get_today_working_tasks(&self) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| !task.archived && task.status == TaskStatus::Working)
            .collect()
    }

    pub fn get_today_pending_high_priority_tasks(&self) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| {
                !task.archived 
                && task.status == TaskStatus::Pending 
                && task.priority == Priority::High
            })
            .collect()
    }

    pub fn get_blocked_tasks(&self) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| !task.archived && task.status == TaskStatus::Blocked)
            .collect()
    }

    pub fn get_rolling_tasks(&self) -> Vec<&Task> {
        let now = Local::now();
        let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap();
        let today_start_utc = Local.from_local_datetime(&today_start).unwrap().with_timezone(&Utc);

        self.tasks
            .values()
            .filter(|task| {
                !task.archived 
                && (task.status == TaskStatus::Pending || task.status == TaskStatus::Working || task.status == TaskStatus::Blocked)
                && task.date_created < today_start_utc
            })
            .collect()
    }

    pub fn get_tasks_completed_in_days(&self, days: u32) -> Vec<&Task> {
        let now = Local::now();
        let cutoff_date = now - chrono::Duration::days(days as i64);
        let cutoff_utc = cutoff_date.with_timezone(&Utc);

        self.tasks
            .values()
            .filter(|task| {
                if let Some(completed_date) = &task.date_completed {
                    completed_date >= &cutoff_utc
                } else {
                    false
                }
            })
            .collect()
    }

    pub fn get_tasks_created_in_days(&self, days: u32) -> Vec<&Task> {
        let now = Local::now();
        let cutoff_date = now - chrono::Duration::days(days as i64);
        let cutoff_utc = cutoff_date.with_timezone(&Utc);

        self.tasks
            .values()
            .filter(|task| task.date_created >= cutoff_utc)
            .collect()
    }

    pub fn archive_old_completed_tasks(&mut self, days: u32) -> Result<usize, StorageError> {
        let now = Local::now();
        let cutoff_date = now - chrono::Duration::days(days as i64);
        let cutoff_utc = cutoff_date.with_timezone(&Utc);

        let mut archived_count = 0;
        for task in self.tasks.values_mut() {
            if task.status == TaskStatus::Completed 
                && !task.archived
                && task.date_completed.as_ref().map_or(false, |date| date < &cutoff_utc) {
                task.archive();
                archived_count += 1;
            }
        }

        if archived_count > 0 {
            self.save()?;
        }

        Ok(archived_count)
    }

    pub fn get_productivity_stats(&self, days: u32) -> ProductivityStats {
        let completed_tasks = self.get_tasks_completed_in_days(days);
        let created_tasks = self.get_tasks_created_in_days(days);
        
        let total_completed = completed_tasks.len();
        let total_created = created_tasks.len();
        
        let avg_completion_time = if !completed_tasks.is_empty() {
            let total_duration: i64 = completed_tasks
                .iter()
                .filter_map(|task| {
                    if let (Some(started), Some(completed)) = (&task.date_started, &task.date_completed) {
                        Some((completed.timestamp() - started.timestamp()) / 3600) // hours
                    } else {
                        None
                    }
                })
                .sum();
            
            if total_completed > 0 {
                Some(total_duration as f64 / total_completed as f64)
            } else {
                None
            }
        } else {
            None
        };

        let completion_rate = if total_created > 0 {
            (total_completed as f64 / total_created as f64) * 100.0
        } else {
            0.0
        };

        let active_tasks = self.get_active_tasks().len();
        let blocked_tasks = self.get_blocked_tasks().len();

        ProductivityStats {
            days,
            total_completed,
            total_created,
            active_tasks,
            blocked_tasks,
            completion_rate,
            avg_completion_time_hours: avg_completion_time,
        }
    }

    fn save(&self) -> Result<(), StorageError> {
        self.storage.save_tasks(&self.tasks)
    }
}