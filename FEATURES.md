# Mustardlist features

Mustardlist is a native, offline-first desktop todo app inspired by the early Wunderlist interface. This document describes the features available in the current implementation.

## Task management

- **Quick add:** Add a task from the dark quick-add bar with `Enter`.
- **Task titles:** Edit a task title directly in the task details panel. Empty titles are not saved.
- **Completion:** Toggle tasks complete or incomplete with the checkbox. Completed tasks move into a collapsible `Completed` section.
- **Starred tasks:** Mark important tasks with the star control. Starred tasks are collected in the `Starred` view.
- **Due dates:** Assign a due date while creating a task or from its details panel.
- **Notes:** Add and edit a multiline note for every task. Notes are saved locally as they change.
- **Subtasks:** Add subtasks with the plus button or `Enter`, mark them complete, and remove them individually.
- **Task details:** Click a task title to open a detail drawer with title, starred state, due date, note, subtasks, and delete controls.
- **Delete:** Delete a task from its details panel. Its subtasks are removed with it.
- **Ordering:** Drag tasks to reorder them within the same list and completion group. The order is persisted.

## Due-date tools

Due dates can be selected from both the quick-add bar and the task details panel.

- Presets for **Today**, **Tomorrow**, and **+1 week**.
- A calendar picker with previous/next month navigation.
- Selection of any valid calendar date.
- Clear/remove due dates.
- Local-date handling based on the computer's local time zone.
- Friendly labels such as `Today` and `Tomorrow` in task rows.

The `Today` view shows tasks whose due date is the current local date.

## Views and navigation

The sidebar provides these views:

- **Inbox:** Tasks in the protected Inbox list.
- **Starred:** All starred tasks.
- **Today:** Tasks due today.
- **Custom lists:** User-created lists and their tasks.
- **Completed section:** Completed tasks can be expanded within the current view. The current sidebar does not expose a separate global Completed entry.

Sidebar rows show counts for matching incomplete tasks. The selected view is remembered locally between launches.

## List management

- Create custom lists from the `Add a list…` field.
- Rename the selected custom list inline or through its context menu.
- Archive and restore custom lists.
- Expand or collapse the archived-list group.
- Delete custom lists. Deleting a list also deletes its tasks and subtasks.
- Drag active custom lists to reorder them.
- Drag a task onto Inbox or an active custom list to move it.
- Inbox cannot be deleted, and archived lists cannot receive moved tasks.

## Search and keyboard shortcuts

Search is local to the current view. It performs a case-insensitive partial match against task titles and notes.

| Shortcut | Action |
| --- | --- |
| `Enter` in quick add | Create a task |
| `Enter` in Add a list | Create a list |
| `Enter` while renaming a list | Save the list name |
| `Enter` in Add a subtask | Create a subtask |
| `Ctrl+F` / `Cmd+F` | Open and focus search |
| `Escape` | Close list rename, task details, or search |

Search can also be opened with the magnifying-glass button in the sidebar and closed with the `×` button.

## Background customization

The gear button in the lower-right corner opens the background picker. Background choices are stored locally for each view/list, and all assets are bundled with the app for offline use.

Available backgrounds:

- Canal (default)
- White & gray
- Orange gradient
- Green gradient
- Blue gradient
- Sky blue gradient
- Red gradient
- Yellow gradient
- Purple gradient
- Pink gradient
- Yellow paper
- Relaxing summer
- Golden afternoon
- Work area
- Paris at night
- Afternoon beach sunset
- Snow forest
- Retro desktop pattern
- Golden Gate Bridge
- Pale Blue Dot

## Offline and local storage

- Native Rust desktop application using `eframe`/`egui`.
- Local SQLite database with the bundled SQLite library.
- Automatic persistence for tasks, notes, due dates, stars, completion state, subtasks, lists, ordering, selected view, and backgrounds.
- SQLite foreign-key constraints and cascading deletion for related tasks and subtasks.
- Database schema initialization and migrations for older local databases.
- Existing local data from the earlier Windlist database location is migrated when detected.
- First launch seeds representative sample lists and Inbox tasks.
- If the local database cannot be opened, Mustardlist falls back to temporary in-memory storage for that session and shows an error banner.
- An `OFFLINE` indicator is shown in the sidebar.

Application data is stored in the operating system's standard local application-data directory:

- macOS: `~/Library/Application Support/com.Mustardlist.Mustardlist/`
- Windows: `%LOCALAPPDATA%\\Mustardlist\\Mustardlist\\data\\`
- Linux: `$XDG_DATA_HOME/mustardlist/` or `~/.local/share/mustardlist/`

## Interface and interaction design

- Compact two-column desktop layout with a fixed sidebar and central workspace.
- Optional task detail drawer that appears beside the task list on wider windows.
- Light, paper-like visual theme with custom-painted controls and icons.
- Scrollable sidebar, task list, and task details.
- Hover states, selected-task highlighting, empty-state messages, and drag-and-drop insertion indicators.
- Dismissible error banner for storage failures.

## Local account lock

- **First launch:** Create a single local account with a username and a password of at least 8 characters.
- **Unlock:** On every subsequent launch, enter the account password to unlock the app.
- **Password storage:** Passwords are hashed with Argon2 and a random salt before being stored in the local SQLite database; plaintext passwords are never saved.
- **Lock now:** Click the avatar in the sidebar header and choose `Lock now` to return to the lock screen immediately.
- **Change password:** Click the avatar and choose `Change password…`, then confirm the current password and enter the new one.
- **No recovery:** The account exists only on this computer. Forgetting the password means the local data cannot be unlocked.

## Deliberate scope

Mustardlist has no cloud accounts, synchronization, sharing, collaboration, telemetry, remote assets, or runtime internet access. The local account lock is stored entirely on the local computer.
