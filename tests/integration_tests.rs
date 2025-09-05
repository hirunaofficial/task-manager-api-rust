use task_manager_api_rust::models::Task;
use chrono::Utc;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task {
            id: 1,
            title: "Test Task".to_string(),
            description: Some("Test Description".to_string()),
            completed: false,
            created_at: Utc::now(),
        };

        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Test Task");
        assert_eq!(task.description, Some("Test Description".to_string()));
        assert!(!task.completed);
    }

    #[test]
    fn test_task_completion() {
        let mut task = Task {
            id: 1,
            title: "Test Task".to_string(),
            description: None,
            completed: false,
            created_at: Utc::now(),
        };

        assert!(!task.completed);
        
        task.completed = true;
        assert!(task.completed);
    }
}
