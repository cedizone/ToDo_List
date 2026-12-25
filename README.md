# Rust To-Do List

**A to-do list that runs in the terminal**

## What it is

A command-line app, written in Rust, for keeping a list of tasks with due dates.

## The problem it solves

People who work in a terminal all day lose time by switching to another app for a reminder. This keeps the list, and the warnings, where they already are.

## How it works

1. The app waits for commands: `add`, `remove`, `list`, `settime` and `exit`.
2. Tasks are kept in memory, with the name as the key.
3. A second thread is designed to wake every five minutes and point out tasks due within the hour.
4. Both threads share one list. A lock makes sure that only one of them changes it at a time.
5. Late tasks are marked OVERDUE, and close ones DUE SOON.

## What you need

- **Language:** Rust, installed from rust-lang.org. It includes Cargo, the build tool.
- **Library:** chrono, for dates and times. Cargo downloads it for you.
- **Computer:** Windows, Mac or Linux, with a terminal

## Build it yourself

1. Clone the repository.
2. Read `src/main.rs` from top to bottom. The whole program is one file.
3. Fix the open issues listed below.
4. Run `cargo run --release`.
5. Add a task with `add report 2027-01-15 14:30`, then type `list`.

## Current status

This is a learning project, and the version on GitHub does not compile yet. The reminder thread and the settime command are unfinished, and the date conversion needs a correction.

## What I learned

Rust refuses to build code in which two threads could change the same data at once. That is frustrating at first, and then very reassuring.

## Commands

| Command | What it does |
|---|---|
| `add <name> <YYYY-MM-DD> <HH:MM>` | Adds a task. The name is one word. |
| `remove <name>` | Removes a task |
| `list` | Shows every task and the minutes left |
| `settime <name> <HH:MM>` | Changes the time of a task (unfinished) |
| `exit` | Closes the app |

## What to fix first

1. `main` calls `check_due_items`, but only a method with that name exists. Call the method on the list.
2. `set_item_time` has not been written yet.
3. Import `chrono::TimeZone`, which the date conversion needs.
4. Due times are stored as `Instant`, which cannot be made from a calendar date. Store a `DateTime<Local>` instead.

---

More of my work: [ebenezermensah.com](https://ebenezermensah.com/projects/)
