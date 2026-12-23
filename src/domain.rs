use std::cmp::Ordering;

use time::{Duration, OffsetDateTime, UtcOffset};
use uuid::Uuid;

/// 本机单一账户信息，只保存用户名和密码哈希，不保存明文密码。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// 登录界面与侧边栏账户菜单中显示的用户名。
    pub username: String,
    /// Argon2 PHC 格式的密码哈希字符串，用于解锁校验与修改密码。
    pub password_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub is_inbox: bool,
    pub archived: bool,
}

impl List {
    pub fn new(name: impl Into<String>, position: i64, is_inbox: bool) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            position,
            is_inbox,
            archived: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    pub id: String,
    pub list_id: String,
    pub title: String,
    pub note: String,
    pub due_date: Option<String>,
    pub completed: bool,
    pub starred: bool,
    pub position: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Todo {
    pub fn new(list_id: impl Into<String>, title: impl Into<String>, position: i64) -> Self {
        let now = unix_timestamp();

        Self {
            id: Uuid::new_v4().to_string(),
            list_id: list_id.into(),
            title: title.into(),
            note: String::new(),
            due_date: None,
            completed: false,
            starred: false,
            position,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = unix_timestamp();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subtask {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub completed: bool,
    pub position: i64,
}

impl Subtask {
    pub fn new(task_id: impl Into<String>, title: impl Into<String>, position: i64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            task_id: task_id.into(),
            title: title.into(),
            completed: false,
            position,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub lists: Vec<List>,
    pub tasks: Vec<Todo>,
    pub subtasks: Vec<Subtask>,
}

impl Snapshot {
    pub fn inbox_id(&self) -> Option<&str> {
        self.lists
            .iter()
            .find(|list| list.is_inbox)
            .map(|list| list.id.as_str())
    }

    pub fn next_task_position(&self, list_id: &str) -> i64 {
        self.tasks
            .iter()
            .filter(|task| task.list_id == list_id)
            .map(|task| task.position)
            .max()
            .unwrap_or(-1)
            + 1
    }

    pub fn next_list_position(&self) -> i64 {
        self.lists
            .iter()
            .map(|list| list.position)
            .max()
            .unwrap_or(-1)
            + 1
    }

    pub fn next_subtask_position(&self, task_id: &str) -> i64 {
        self.subtasks
            .iter()
            .filter(|subtask| subtask.task_id == task_id)
            .map(|subtask| subtask.position)
            .max()
            .unwrap_or(-1)
            + 1
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Navigation {
    Inbox,
    Starred,
    Today,
    Completed,
    List(String),
}

impl Navigation {
    pub fn title<'a>(&'a self, snapshot: &'a Snapshot) -> &'a str {
        match self {
            Self::Inbox => "Inbox",
            Self::Starred => "Starred",
            Self::Today => "Today",
            Self::Completed => "Completed",
            Self::List(id) => snapshot
                .lists
                .iter()
                .find(|list| &list.id == id)
                .map_or("List", |list| list.name.as_str()),
        }
    }

    pub fn accepts(&self, task: &Todo, snapshot: &Snapshot) -> bool {
        let today = today_string();

        match self {
            Self::Inbox => snapshot.inbox_id().is_some_and(|id| task.list_id == id),
            Self::Starred => task.starred,
            Self::Today => task.due_date.as_deref() == Some(today.as_str()),
            Self::Completed => task.completed,
            Self::List(id) => task.list_id == *id,
        }
    }
}

pub fn sort_tasks(left: &&Todo, right: &&Todo) -> Ordering {
    left.completed
        .cmp(&right.completed)
        .then_with(|| left.position.cmp(&right.position))
        .then_with(|| left.created_at.cmp(&right.created_at))
}

pub fn unix_timestamp() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

pub fn today_string() -> String {
    today_date().to_string()
}

pub fn today_date() -> time::Date {
    local_now().date()
}

pub fn tomorrow_string() -> String {
    (local_now().date() + Duration::DAY).to_string()
}

pub fn week_end_string() -> String {
    (local_now().date() + Duration::days(7)).to_string()
}

pub fn friendly_due_date(value: &str) -> String {
    if value == today_string() {
        String::from("Today")
    } else if value == tomorrow_string() {
        String::from("Tomorrow")
    } else {
        value.to_owned()
    }
}

fn local_now() -> OffsetDateTime {
    let now = OffsetDateTime::now_utc();

    UtcOffset::current_local_offset()
        .map(|offset| now.to_offset(offset))
        .unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        let inbox = List::new("Inbox", 0, true);
        let work = List::new("Work", 1, false);
        let mut today = Todo::new(&inbox.id, "Today", 0);
        today.due_date = Some(today_string());
        let mut starred = Todo::new(&work.id, "Important", 0);
        starred.starred = true;

        Snapshot {
            lists: vec![inbox, work],
            tasks: vec![today, starred],
            subtasks: vec![],
        }
    }

    #[test]
    fn smart_lists_select_expected_tasks() {
        let data = snapshot();

        assert!(Navigation::Today.accepts(&data.tasks[0], &data));
        assert!(!Navigation::Today.accepts(&data.tasks[1], &data));
        assert!(Navigation::Starred.accepts(&data.tasks[1], &data));
        assert!(Navigation::Inbox.accepts(&data.tasks[0], &data));
    }

    #[test]
    fn positions_increment_within_parent() {
        let data = snapshot();
        let inbox = data.inbox_id().expect("inbox exists");

        assert_eq!(data.next_task_position(inbox), 1);
        assert_eq!(data.next_list_position(), 2);
    }
}
