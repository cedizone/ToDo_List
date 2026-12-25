# Rust To-Do List

**A to-do list that runs in the terminal**

## What it is

A command-line app, written in Rust, for keeping a list of tasks with due dates.

## The problem it solves

People who work in a terminal all day lose time by switching to another app for a reminder. This keeps the list, and the warnings, where they already are.

## How it works

1. The app waits for commands: `add`, `remove`, `list`, `settime` and `exit`.
2. Tasks are kept in memory, with the name as the key.
3. A second thread wakes every five minutes and prints a reminder for tasks due within the hour.
4. Both threads share one list. A lock makes sure that only one of them changes it at a time.
5. The list shows the earliest task first. Late tasks are marked OVERDUE, and close ones DUE SOON.

## What you need

- **Language:** Rust, installed from rust-lang.org. It includes Cargo, the build tool.
- **Library:** chrono, for dates and times. Cargo downloads it for you.
- **Computer:** Windows, Mac or Linux, with a terminal

## Build it yourself

1. Clone the repository.
2. Read `src/main.rs` from top to bottom. The whole program is one file.
3. Run `cargo run --release`.
4. Add a task with `add report 2027-01-15 14:30`, then type `list`.
5. Run `cargo test` to check the rules for due times, wrong input and the shared list.

## Good to know

Tasks are kept in memory only, so the list is empty each time the app starts. Saving it to a file is a good next step.

`src/main.exe` is an old build. Use `cargo run` to get the current version.

## What I learned

Rust refuses to build code in which two threads could change the same data at once. That is frustrating at first, and then very reassuring.

## Commands

| Command | What it does |
|---|---|
| `add <name> <YYYY-MM-DD> <HH:MM>` | Adds a task. The name is one word. |
| `remove <name>` | Removes a task |
| `list` | Shows every task and the minutes left |
| `settime <name> <HH:MM>` | Changes the time of a task and keeps its date |
| `exit` | Closes the app |

---

More of my work: [ebenezermensah.com](https://ebenezermensah.com/projects/)
