# How to use Mustardlist

This guide explains how to use the features described in [FEATURES.md](FEATURES.md).

## Getting started

1. Launch Mustardlist.
2. On the first launch, create your local account: enter a username, a password of at least 8 characters, and confirm the password. The password is hashed with Argon2 and stored only on this computer.
3. On later launches, enter the account password on the `Unlock Mustardlist` screen to open the app.
4. Use the sample lists and Inbox tasks to explore the interface, or select a list from the sidebar.
5. Confirm that the `OFFLINE` label is visible in the sidebar. Your data is stored locally and is saved automatically.

## Account and lock

### Lock the app

1. Click the avatar in the top-left of the sidebar.
2. Select `Lock now`.
3. Enter your password to unlock again.

### Change the password

1. Click the avatar in the top-left of the sidebar.
2. Select `Change password…`.
3. Enter the current password, the new password, and confirm the new password.
4. Click `Update password`.

If you forget the password, the local data cannot be unlocked or recovered; Mustardlist stores no password recovery information.

## Add and manage tasks

### Add a task

1. Select **Inbox** or a custom list in the sidebar.
2. Click the quick-add field labeled `Add a task to…`.
3. Type the task title.
4. Optionally choose a due date with the calendar button or mark the task as starred with the star button.
5. Press `Enter`.

When adding from **Starred** or **Today**, the task is created in Inbox and receives the matching starred or due-date setting. Empty task titles are ignored.

### Open task details

1. Click the task title or row.
2. Use the details drawer that opens beside the task list.
3. Click outside the task rows, the `×` button, or press `Escape` to close the drawer.

The detail drawer is shown beside the list on wider windows.

### Edit a task title

1. Open the task details drawer.
2. Click the title field at the top.
3. Replace or edit the text.
4. Leave the field or continue working; the change is saved automatically.

### Complete or reopen a task

1. Click the checkbox at the left side of a task row.
2. The task moves to or from the collapsible `Completed` section.
3. Click the checkbox again to reopen a completed task.

### Star or unstar a task

1. Click the star at the right side of a task row, or use **Add to starred** in the details drawer.
2. Click the star again to remove the starred state.
3. Select **Starred** in the sidebar to view all starred tasks.

### Add a note

1. Open the task details drawer.
2. Click the **NOTE** text area.
3. Type or edit the note.
4. Leave the text area; the note is saved as it changes.

### Add and manage subtasks

1. Open the task details drawer.
2. Under **SUBTASKS**, type a subtask in `Add a subtask…`.
3. Press `Enter` or click `+` to add it.
4. Click a subtask checkbox to complete or reopen it.
5. Click the `×` beside a subtask to delete it.

### Delete a task

1. Open the task details drawer.
2. Click **Delete task**.
3. The task and its subtasks are deleted immediately.

### Reorder tasks

1. Move the pointer over the task title area until it can be dragged.
2. Drag the task above or below another task in the same list.
3. Release when the blue insertion line appears.

Tasks can be reordered only within the same list and the same active/completed group.

## Set due dates

### Use a preset

1. In the quick-add bar, click the calendar button before adding a task, or open an existing task's details drawer.
2. Select **Today**, **Tomorrow**, or **+1 week**.
3. For an existing task, the due date is saved immediately. For a new task, press `Enter` to create it with that date.

### Choose a date from the calendar

1. Open the calendar button in the quick-add bar or task details drawer.
2. Use `‹` or `›` to move between months.
3. Click any valid date.
4. Close the picker by clicking outside it.

### Remove a due date

1. Open the task details drawer.
2. Click the `×` beside the due-date controls, or choose **Clear due date** in the calendar picker.

### View tasks due today

1. Click **Today** in the sidebar.
2. Review tasks whose due date matches the computer's local date.

## Use views and navigation

1. Click **Inbox**, **Starred**, **Today**, or a custom list in the sidebar.
2. Use the number beside a sidebar item as the count of matching incomplete tasks.
3. In a list with completed tasks, click `▸ Completed (count)` to expand them.
4. Click `▾ Completed (count)` to collapse the completed section again.

Completed tasks are available inside the current view. The current interface does not provide a separate global Completed sidebar entry.

## Create and manage lists

### Create a custom list

1. Click `Add a list…` at the bottom of the sidebar.
2. Type a list name.
3. Press `Enter`.
4. Mustardlist creates the list and switches to it.

### Rename a list

1. Right-click a custom list in the sidebar.
2. Select **Rename list**.
3. Edit the inline name field.
4. Press `Enter` to save, or press `Escape` to cancel.

### Archive or restore a list

1. Right-click a custom list.
2. Select **Archive list**.
3. To find it later, click the `▸ Archived (count)` group in the sidebar.
4. Right-click the archived list and select **Restore list**.

Archiving hides a list from the active-list area but keeps its tasks and data.

### Delete a list

1. Right-click a custom list.
2. Select **Delete list**.
3. The list, its tasks, and its subtasks are deleted immediately.

Inbox is protected and cannot be deleted.

### Reorder lists

1. Drag an active custom-list row up or down.
2. Release when the blue insertion line appears.
3. The new order is saved automatically.

### Move a task to another list

1. Drag a task by its title area.
2. Move it over **Inbox** or an active custom list.
3. Release when the destination row is outlined in blue.

Archived lists cannot receive moved tasks.

## Search tasks

1. Click the magnifying-glass button in the sidebar, or press `Ctrl+F` on Windows/Linux or `Cmd+F` on macOS.
2. Type a search term.
3. Review matching tasks in the current view.
4. Search matches text in task titles and notes, regardless of letter case.
5. Click `×` to clear and close search, or press `Escape` to close it.

Search is scoped to the selected view; it does not search every list at once.

## Change a background

1. Select the view or custom list whose background you want to change.
2. Click the gear button in the lower-right corner of the workspace.
3. Hover over thumbnails to see their names.
4. Click a background thumbnail.
5. Switch to another view and back to confirm that each view/list retains its own background.

The picker includes gradients, solid/paper styles, and bundled image backgrounds such as Canal, Relaxing summer, Paris at night, Snow forest, Golden Gate Bridge, and Pale Blue Dot.

## Keyboard shortcuts

| Shortcut | Use |
| --- | --- |
| `Enter` in quick add | Add a task |
| `Enter` in `Add a list…` | Create a list |
| `Enter` while renaming a list | Save the list name |
| `Enter` in `Add a subtask…` | Add a subtask |
| `Ctrl+F` / `Cmd+F` | Open and focus search |
| `Escape` | Close list rename, task details, or search |

## Local data and offline behavior

1. Use Mustardlist normally; tasks, lists, notes, dates, stars, ordering, selected view, and backgrounds save automatically.
2. No network connection is required; the local account is stored in the same local SQLite database.
3. If the database cannot be opened, read the error banner at the top of the workspace. Mustardlist uses temporary in-memory storage for that session, so changes made during the fallback session are not durable.
4. Dismiss the error banner with its `×` button after reviewing it.

Local data is stored in the standard application-data directory for the operating system. Existing local databases are initialized or migrated automatically when Mustardlist starts.

## Interface tips

- Scroll the sidebar to reach more lists.
- Scroll the task list when a view contains many tasks.
- Scroll the task details drawer to reach notes, subtasks, and delete controls.
- Click an empty area of the task list to close the details drawer.
- Empty views display a message instead of a blank panel.
