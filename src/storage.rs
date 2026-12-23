use std::fs;
use std::path::Path;
use std::time::Duration;

use directories::ProjectDirs;
use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

use crate::domain::{Account, List, Snapshot, Subtask, Todo, today_string, unix_timestamp};

const SCHEMA_VERSION: i64 = 3;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("could not determine an application data directory")]
    MissingDataDirectory,
    #[error("could not create the application data directory: {0}")]
    CreateDataDirectory(#[source] std::io::Error),
    #[error("could not migrate the existing local database: {0}")]
    MigrateDatabase(#[source] rusqlite::Error),
    #[error("database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
}

pub struct Storage {
    connection: Connection,
}

impl Storage {
    pub fn open_default() -> Result<Self, StorageError> {
        let project = ProjectDirs::from("com", "Mustardlist", "Mustardlist")
            .ok_or(StorageError::MissingDataDirectory)?;
        let data_dir = project.data_local_dir();
        fs::create_dir_all(data_dir).map_err(StorageError::CreateDataDirectory)?;
        let database = data_dir.join("mustardlist.db");

        if !database.exists() {
            let legacy_name = concat!("Wind", "list");
            if let Some(legacy_project) = ProjectDirs::from("com", legacy_name, legacy_name) {
                let legacy_database = legacy_project
                    .data_local_dir()
                    .join(concat!("wind", "list.db"));
                migrate_database_if_needed(&legacy_database, &database)
                    .map_err(StorageError::MigrateDatabase)?;
            }
        }

        Self::open(database)
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let connection = Connection::open(path)?;
        let mut storage = Self { connection };
        storage.initialize()?;
        Ok(storage)
    }

    pub fn open_memory() -> Result<Self, StorageError> {
        let connection = Connection::open_in_memory()?;
        let mut storage = Self { connection };
        storage.initialize()?;
        Ok(storage)
    }

    pub fn load(&self) -> Result<Snapshot, StorageError> {
        let mut list_statement = self.connection.prepare(
            "SELECT id, name, position, is_inbox, is_archived
                 FROM lists ORDER BY position, name",
        )?;
        let lists = list_statement
            .query_map([], |row| {
                Ok(List {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    position: row.get(2)?,
                    is_inbox: row.get::<_, i64>(3)? != 0,
                    archived: row.get::<_, i64>(4)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut task_statement = self.connection.prepare(
            "SELECT id, list_id, title, note, due_date, completed, starred, position, created_at, updated_at
             FROM tasks ORDER BY position, created_at",
        )?;
        let tasks = task_statement
            .query_map([], |row| {
                Ok(Todo {
                    id: row.get(0)?,
                    list_id: row.get(1)?,
                    title: row.get(2)?,
                    note: row.get(3)?,
                    due_date: row.get(4)?,
                    completed: row.get::<_, i64>(5)? != 0,
                    starred: row.get::<_, i64>(6)? != 0,
                    position: row.get(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut subtask_statement = self.connection.prepare(
            "SELECT id, task_id, title, completed, position FROM subtasks ORDER BY position",
        )?;
        let subtasks = subtask_statement
            .query_map([], |row| {
                Ok(Subtask {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    title: row.get(2)?,
                    completed: row.get::<_, i64>(3)? != 0,
                    position: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Snapshot {
            lists,
            tasks,
            subtasks,
        })
    }

    pub fn save_list(&self, list: &List) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO lists
                (id, name, position, is_inbox, is_archived, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, position = excluded.position,
                is_inbox = excluded.is_inbox, is_archived = excluded.is_archived,
                updated_at = excluded.updated_at",
            params![
                list.id,
                list.name,
                list.position,
                i64::from(list.is_inbox),
                i64::from(list.archived),
                unix_timestamp()
            ],
        )?;
        Ok(())
    }

    pub fn delete_list(&self, id: &str) -> Result<(), StorageError> {
        self.connection
            .execute("DELETE FROM lists WHERE id = ?1 AND is_inbox = 0", [id])?;
        Ok(())
    }

    pub fn save_list_positions(&self, lists: &[List]) -> Result<(), StorageError> {
        let transaction = self.connection.unchecked_transaction()?;
        for list in lists {
            transaction.execute(
                "UPDATE lists SET position = ?1, updated_at = ?2 WHERE id = ?3",
                params![list.position, unix_timestamp(), list.id],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn save_task(&self, task: &Todo) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO tasks
                (id, list_id, title, note, due_date, completed, starred, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET list_id = excluded.list_id, title = excluded.title,
                note = excluded.note, due_date = excluded.due_date, completed = excluded.completed,
                starred = excluded.starred, position = excluded.position, updated_at = excluded.updated_at",
            params![
                task.id,
                task.list_id,
                task.title,
                task.note,
                task.due_date,
                i64::from(task.completed),
                i64::from(task.starred),
                task.position,
                task.created_at,
                task.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn delete_task(&self, id: &str) -> Result<(), StorageError> {
        self.connection
            .execute("DELETE FROM tasks WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn save_task_positions(&self, tasks: &[Todo]) -> Result<(), StorageError> {
        let transaction = self.connection.unchecked_transaction()?;
        for task in tasks {
            transaction.execute(
                "UPDATE tasks SET position = ?1, updated_at = ?2 WHERE id = ?3",
                params![task.position, task.updated_at, task.id],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn save_subtask(&self, subtask: &Subtask) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO subtasks (id, task_id, title, completed, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(id) DO UPDATE SET title = excluded.title, completed = excluded.completed,
                position = excluded.position, updated_at = excluded.updated_at",
            params![
                subtask.id,
                subtask.task_id,
                subtask.title,
                i64::from(subtask.completed),
                subtask.position,
                unix_timestamp(),
            ],
        )?;
        Ok(())
    }

    pub fn delete_subtask(&self, id: &str) -> Result<(), StorageError> {
        self.connection
            .execute("DELETE FROM subtasks WHERE id = ?1", [id])?;
        Ok(())
    }

    /// 读取本机唯一账户（表内固定 id = 1）；尚未创建账户时返回 `None`。
    pub fn load_account(&self) -> Result<Option<Account>, StorageError> {
        Ok(self
            .connection
            .query_row(
                "SELECT username, password_hash FROM account WHERE id = 1",
                [],
                |row| {
                    Ok(Account {
                        username: row.get(0)?,
                        password_hash: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    /// 保存本机唯一账户（新增或覆盖 id = 1 的那一行），仅接受已哈希的密码字符串。
    pub fn save_account(&self, account: &Account) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO account (id, username, password_hash, created_at, updated_at)
             VALUES (1, ?1, ?2, ?3, ?3)
             ON CONFLICT(id) DO UPDATE SET username = excluded.username,
                password_hash = excluded.password_hash, updated_at = excluded.updated_at",
            params![account.username, account.password_hash, unix_timestamp()],
        )?;
        Ok(())
    }

    /// 更新本机唯一账户的密码哈希与更新时间；账户不存在时不做任何修改。
    pub fn update_account_password(&self, password_hash: &str) -> Result<(), StorageError> {
        self.connection.execute(
            "UPDATE account SET password_hash = ?1, updated_at = ?2 WHERE id = 1",
            params![password_hash, unix_timestamp()],
        )?;
        Ok(())
    }

    pub fn load_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self
            .connection
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn save_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }

    fn initialize(&mut self) -> Result<(), StorageError> {
        self.connection.pragma_update(None, "foreign_keys", "ON")?;
        self.connection.pragma_update(None, "journal_mode", "WAL")?;
        self.connection
            .pragma_update(None, "synchronous", "NORMAL")?;

        let transaction = self.connection.transaction()?;
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_meta (
                version INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS lists (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL CHECK(length(trim(name)) > 0),
                position INTEGER NOT NULL,
                is_inbox INTEGER NOT NULL DEFAULT 0 CHECK(is_inbox IN (0, 1)),
                is_archived INTEGER NOT NULL DEFAULT 0 CHECK(is_archived IN (0, 1)),
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
             );
             CREATE UNIQUE INDEX IF NOT EXISTS one_inbox ON lists(is_inbox) WHERE is_inbox = 1;
             CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                list_id TEXT NOT NULL REFERENCES lists(id) ON DELETE CASCADE,
                title TEXT NOT NULL CHECK(length(trim(title)) > 0),
                note TEXT NOT NULL DEFAULT '',
                due_date TEXT,
                completed INTEGER NOT NULL DEFAULT 0 CHECK(completed IN (0, 1)),
                starred INTEGER NOT NULL DEFAULT 0 CHECK(starred IN (0, 1)),
                position INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS tasks_by_list_position ON tasks(list_id, position);
             CREATE INDEX IF NOT EXISTS tasks_by_due_date ON tasks(due_date);
             CREATE TABLE IF NOT EXISTS subtasks (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
                title TEXT NOT NULL CHECK(length(trim(title)) > 0),
                completed INTEGER NOT NULL DEFAULT 0 CHECK(completed IN (0, 1)),
                position INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS subtasks_by_task_position ON subtasks(task_id, position);
             CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS account (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                username TEXT NOT NULL CHECK(length(trim(username)) > 0),
                password_hash TEXT NOT NULL CHECK(length(password_hash) > 0),
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
             );",
        )?;

        let existing_version: Option<i64> = transaction
            .query_row("SELECT version FROM schema_meta LIMIT 1", [], |row| {
                row.get(0)
            })
            .optional()?;

        let has_archive_column = {
            let mut statement = transaction.prepare("PRAGMA table_info(lists)")?;
            let mut rows = statement.query([])?;
            let mut found = false;
            while let Some(row) = rows.next()? {
                let name: String = row.get(1)?;
                if name == "is_archived" {
                    found = true;
                    break;
                }
            }
            found
        };
        if !has_archive_column {
            transaction.execute_batch(
                "ALTER TABLE lists ADD COLUMN is_archived INTEGER NOT NULL DEFAULT 0
                 CHECK(is_archived IN (0, 1));",
            )?;
        }

        match existing_version {
            Some(version) if version < SCHEMA_VERSION => {
                transaction.execute("UPDATE schema_meta SET version = ?1", [SCHEMA_VERSION])?;
            }
            None => {
                transaction.execute(
                    "INSERT INTO schema_meta (version) VALUES (?1)",
                    [SCHEMA_VERSION],
                )?;
            }
            _ => {}
        }

        seed_if_empty(&transaction)?;
        transaction.commit()?;
        Ok(())
    }
}

fn migrate_database_if_needed(source: &Path, destination: &Path) -> Result<(), rusqlite::Error> {
    if destination.exists() || !source.exists() {
        return Ok(());
    }

    let source_connection =
        Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut destination_connection = Connection::open(destination)?;
    let result = {
        let backup =
            rusqlite::backup::Backup::new(&source_connection, &mut destination_connection)?;
        backup.run_to_completion(32, Duration::from_millis(10), None)
    };
    if let Err(error) = result {
        drop(destination_connection);
        let _ = fs::remove_file(destination);
        return Err(error);
    }
    Ok(())
}

fn seed_if_empty(connection: &Connection) -> Result<(), rusqlite::Error> {
    let list_count: i64 =
        connection.query_row("SELECT COUNT(*) FROM lists", [], |row| row.get(0))?;
    if list_count > 0 {
        return Ok(());
    }

    let inbox = List::new("Inbox", 0, true);
    let shopping = List::new("Shopping", 1, false);
    let work = List::new("Work", 2, false);
    let vacation = List::new("Vacation to Paris", 3, false);
    let bills = List::new("Bills", 4, false);
    let wishlist = List::new("Wish List", 5, false);
    let birthday = List::new("Tom's Birthday Party", 6, false);

    for list in [
        &inbox, &shopping, &work, &vacation, &bills, &wishlist, &birthday,
    ] {
        connection.execute(
            "INSERT INTO lists
                (id, name, position, is_inbox, is_archived, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![
                list.id,
                list.name,
                list.position,
                i64::from(list.is_inbox),
                i64::from(list.archived),
                unix_timestamp(),
            ],
        )?;
    }

    let titles = [
        "Pick up Jeff's Prescription",
        "Order more formula from Amazon",
        "Ask Mom to Babysit Tom",
        "Make a doctors appointment",
        "Email Jenny from Google",
    ];
    for (position, title) in titles.into_iter().enumerate() {
        let mut task = Todo::new(&inbox.id, title, position as i64);
        if position == 4 {
            task.due_date = Some(today_string());
        }
        connection.execute(
            "INSERT INTO tasks
                (id, list_id, title, note, due_date, completed, starred, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                task.id,
                task.list_id,
                task.title,
                task.note,
                task.due_date,
                0,
                0,
                task.position,
                task.created_at,
                task.updated_at,
            ],
        )?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renamed_database_migration_preserves_existing_tasks() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let source = directory.path().join("previous.db");
        let destination = directory.path().join("current.db");
        let storage = Storage::open(&source).expect("source database opens");
        let snapshot = storage.load().expect("source data loads");
        let inbox = snapshot.inbox_id().expect("inbox exists").to_owned();
        storage
            .save_task(&Todo::new(
                &inbox,
                "Keep this task",
                snapshot.next_task_position(&inbox),
            ))
            .expect("task saves");
        drop(storage);

        migrate_database_if_needed(&source, &destination).expect("database migrates");
        let migrated = Storage::open(&destination)
            .expect("migrated database opens")
            .load()
            .expect("migrated data loads");

        assert!(
            migrated
                .tasks
                .iter()
                .any(|task| task.title == "Keep this task")
        );
    }

    #[test]
    fn data_survives_reopening_database() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("mustardlist.db");
        let mut storage = Storage::open(&path).expect("database opens");
        let mut snapshot = storage.load().expect("seed data loads");
        let inbox = snapshot.inbox_id().expect("inbox exists").to_owned();
        let task = Todo::new(&inbox, "Persist me", snapshot.next_task_position(&inbox));
        storage.save_task(&task).expect("task saves");
        drop(storage);

        storage = Storage::open(&path).expect("database reopens");
        snapshot = storage.load().expect("saved data reloads");

        assert!(snapshot.tasks.iter().any(|item| item.title == "Persist me"));
    }

    #[test]
    fn deleting_a_task_cascades_to_subtasks() {
        let storage = Storage::open_memory().expect("memory database opens");
        let snapshot = storage.load().expect("seed data loads");
        let task = snapshot.tasks.first().expect("seed task");
        let subtask = Subtask::new(&task.id, "Child", 0);
        storage.save_subtask(&subtask).expect("subtask saves");
        storage.delete_task(&task.id).expect("task deletes");

        let reloaded = storage.load().expect("data reloads");
        assert!(reloaded.subtasks.iter().all(|item| item.task_id != task.id));
    }

    #[test]
    fn archived_lists_persist() {
        let storage = Storage::open_memory().expect("memory database opens");
        let mut list = storage
            .load()
            .expect("seed data loads")
            .lists
            .into_iter()
            .find(|list| !list.is_inbox)
            .expect("a custom list exists");
        list.archived = true;
        storage.save_list(&list).expect("archived list saves");

        let reloaded = storage.load().expect("archived list reloads");
        assert!(
            reloaded
                .lists
                .iter()
                .any(|saved| saved.id == list.id && saved.archived)
        );
    }

    #[test]
    fn version_one_database_migrates_archive_column() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("legacy.db");
        let connection = Connection::open(&path).expect("legacy database opens");
        connection
            .execute_batch(
                "CREATE TABLE schema_meta (version INTEGER NOT NULL);
                 INSERT INTO schema_meta (version) VALUES (1);
                 CREATE TABLE lists (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    position INTEGER NOT NULL,
                    is_inbox INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL,
                    updated_at INTEGER NOT NULL
                 );
                 INSERT INTO lists
                    (id, name, position, is_inbox, created_at, updated_at)
                 VALUES ('legacy-inbox', 'Inbox', 0, 1, 0, 0);",
            )
            .expect("legacy schema is created");
        drop(connection);

        let storage = Storage::open(&path).expect("legacy database migrates");
        let snapshot = storage.load().expect("migrated data loads");
        assert_eq!(snapshot.lists.len(), 1);
        assert!(!snapshot.lists[0].archived);
    }

    #[test]
    fn account_persists_and_password_hash_can_be_updated() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("mustardlist.db");
        let storage = Storage::open(&path).expect("database opens");
        assert!(
            storage
                .load_account()
                .expect("account query works")
                .is_none()
        );

        let account = Account {
            username: String::from("Alice"),
            password_hash: String::from("first-hash"),
        };
        storage.save_account(&account).expect("account saves");
        drop(storage);

        let storage = Storage::open(&path).expect("database reopens");
        let loaded = storage
            .load_account()
            .expect("account query works")
            .expect("account exists");
        assert_eq!(loaded, account);

        storage
            .update_account_password("second-hash")
            .expect("password hash updates");
        let updated = storage
            .load_account()
            .expect("account query works")
            .expect("account exists");
        assert_eq!(updated.username, "Alice");
        assert_eq!(updated.password_hash, "second-hash");
    }

    #[test]
    fn reordered_lists_and_tasks_persist() {
        let storage = Storage::open_memory().expect("memory database opens");
        let snapshot = storage.load().expect("seed data loads");
        let mut custom_lists: Vec<_> = snapshot
            .lists
            .iter()
            .filter(|list| !list.is_inbox)
            .take(2)
            .cloned()
            .collect();
        custom_lists[0].position = 2;
        custom_lists[1].position = 1;
        storage
            .save_list_positions(&custom_lists)
            .expect("list positions save");

        let inbox_id = snapshot.inbox_id().expect("inbox exists");
        let mut tasks: Vec<_> = snapshot
            .tasks
            .iter()
            .filter(|task| task.list_id == inbox_id)
            .take(2)
            .cloned()
            .collect();
        tasks[0].position = 1;
        tasks[1].position = 0;
        tasks[0].touch();
        tasks[1].touch();
        storage
            .save_task_positions(&tasks)
            .expect("task positions save");

        let reloaded = storage.load().expect("reordered data reloads");
        let reloaded_custom: Vec<_> = reloaded
            .lists
            .iter()
            .filter(|list| !list.is_inbox)
            .take(2)
            .map(|list| list.id.as_str())
            .collect();
        assert_eq!(
            reloaded_custom,
            [custom_lists[1].id.as_str(), custom_lists[0].id.as_str()]
        );
        let reloaded_tasks: Vec<_> = reloaded
            .tasks
            .iter()
            .filter(|task| task.list_id == inbox_id)
            .take(2)
            .map(|task| task.id.as_str())
            .collect();
        assert_eq!(reloaded_tasks, [tasks[1].id.as_str(), tasks[0].id.as_str()]);
    }
}
