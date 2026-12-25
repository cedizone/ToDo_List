use std::collections::HashMap;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};

const CHECK_EVERY: Duration = Duration::from_secs(5 * 60);

struct TodoItem {
    due_time: DateTime<Local>,
}

impl TodoItem {
    fn is_overdue(&self, now: DateTime<Local>) -> bool {
        self.due_time <= now
    }

    fn is_due_soon(&self, now: DateTime<Local>) -> bool {
        !self.is_overdue(now) && self.due_time - now <= chrono::Duration::hours(1)
    }

    fn describe(&self, name: &str, now: DateTime<Local>) -> String {
        let minutes = (self.due_time - now).num_minutes();
        if self.is_overdue(now) {
            format!("{} OVERDUE (by {} minutes)", name, -minutes)
        } else if self.is_due_soon(now) {
            format!("{} DUE SOON (in {} minutes)", name, minutes)
        } else {
            format!("{} (due in {} minutes)", name, minutes)
        }
    }
}

/// Cloning a TodoList gives another handle to the same list, so the command
/// loop and the reminder thread can share it. The lock lets one in at a time.
#[derive(Clone)]
struct TodoList {
    list: Arc<Mutex<HashMap<String, TodoItem>>>,
}

impl TodoList {
    fn new() -> TodoList {
        TodoList {
            list: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn add_item(&self, name: &str, due_time: DateTime<Local>) {
        let mut list = self.list.lock().unwrap();
        list.insert(name.to_string(), TodoItem { due_time });
    }

    fn remove_item(&self, name: &str) -> bool {
        self.list.lock().unwrap().remove(name).is_some()
    }

    /// Changes the time of a task and keeps its date.
    fn set_item_time(&self, name: &str, time: NaiveTime) -> Result<(), String> {
        let mut list = self.list.lock().unwrap();
        let item = list
            .get_mut(name)
            .ok_or_else(|| format!("No item named {}.", name))?;
        item.due_time = to_local(item.due_time.date_naive().and_time(time))?;
        Ok(())
    }

    /// Every task, with the earliest due time first.
    fn get_items(&self, now: DateTime<Local>) -> Vec<String> {
        let list = self.list.lock().unwrap();
        let mut items: Vec<_> = list.iter().collect();
        items.sort_by(|a, b| (a.1.due_time, a.0).cmp(&(b.1.due_time, b.0)));
        items.iter().map(|(name, item)| item.describe(name, now)).collect()
    }

    fn get_due_soon(&self, now: DateTime<Local>) -> Vec<String> {
        let list = self.list.lock().unwrap();
        let mut items: Vec<_> = list.iter().filter(|(_, item)| item.is_due_soon(now)).collect();
        items.sort_by(|a, b| (a.1.due_time, a.0).cmp(&(b.1.due_time, b.0)));
        items.iter().map(|(name, item)| item.describe(name, now)).collect()
    }

    fn check_due_items(&self) {
        loop {
            thread::sleep(CHECK_EVERY);
            for item in self.get_due_soon(Local::now()) {
                println!("\nReminder: {}", item);
            }
        }
    }
}

/// Reads a calendar time as local time. A time that the clocks skip in spring
/// does not exist, so it is refused. A repeated time in autumn means the first.
fn to_local(time: NaiveDateTime) -> Result<DateTime<Local>, String> {
    Local
        .from_local_datetime(&time)
        .earliest()
        .ok_or_else(|| "That time does not exist, because the clocks change then.".to_string())
}

fn parse_time(text: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(text, "%H:%M")
        .map_err(|_| "Invalid time format. Please use HH:MM.".to_string())
}

fn parse_date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|_| "Invalid date format. Please use YYYY-MM-DD.".to_string())
}

/// Runs one command and returns the text to show.
fn run_command(todo_list: &TodoList, tokens: &[&str]) -> Result<String, String> {
    match tokens {
        ["add", name, date] => add(todo_list, name, date, "00:00"),
        ["add", name, date, time] => add(todo_list, name, date, time),
        ["add", ..] => Err("Usage: add <name> <YYYY-MM-DD> <HH:MM>. The name is one word.".into()),
        ["remove", name] => {
            if todo_list.remove_item(name) {
                Ok("Item removed.".into())
            } else {
                Err(format!("No item named {}.", name))
            }
        }
        ["remove", ..] => Err("Usage: remove <name>".into()),
        ["list"] => {
            let items = todo_list.get_items(Local::now());
            if items.is_empty() {
                Ok("No items.".into())
            } else {
                Ok(items.join("\n"))
            }
        }
        ["settime", name, time] => {
            todo_list.set_item_time(name, parse_time(time)?)?;
            Ok("Due time updated.".into())
        }
        ["settime", ..] => Err("Usage: settime <name> <HH:MM>".into()),
        _ => Err("Invalid command. Use add, remove, list, settime or exit.".into()),
    }
}

fn add(todo_list: &TodoList, name: &str, date: &str, time: &str) -> Result<String, String> {
    let due_time = to_local(parse_date(date)?.and_time(parse_time(time)?))?;
    todo_list.add_item(name, due_time);
    Ok("Item added.".into())
}

fn main() {
    let todo_list = TodoList::new();

    // The reminder thread stops by itself when main ends.
    let reminder_list = todo_list.clone();
    thread::spawn(move || reminder_list.check_due_items());

    println!("Commands: add, remove, list, settime, exit");
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }

        let tokens: Vec<&str> = input.split_whitespace().collect();
        match tokens.as_slice() {
            [] => continue,
            ["exit"] => break,
            _ => match run_command(&todo_list, &tokens) {
                Ok(message) | Err(message) => println!("{}", message),
            },
        }
    }

    println!("Exiting program...");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> DateTime<Local> {
        to_local(NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap()).unwrap()
    }

    #[test]
    fn marks_tasks_by_time_left() {
        let list = TodoList::new();
        list.add_item("late", at("2027-01-15 11:30"));
        list.add_item("soon", at("2027-01-15 12:45"));
        list.add_item("later", at("2027-01-15 15:00"));
        let now = at("2027-01-15 12:00");
        assert_eq!(
            list.get_items(now),
            [
                "late OVERDUE (by 30 minutes)",
                "soon DUE SOON (in 45 minutes)",
                "later (due in 180 minutes)"
            ]
        );
        assert_eq!(list.get_due_soon(now), ["soon DUE SOON (in 45 minutes)"]);
    }

    #[test]
    fn settime_keeps_the_date() {
        let list = TodoList::new();
        run_command(&list, &["add", "report", "2027-01-15", "14:30"]).unwrap();
        run_command(&list, &["settime", "report", "09:00"]).unwrap();
        assert_eq!(list.list.lock().unwrap()["report"].due_time, at("2027-01-15 09:00"));
    }

    #[test]
    fn refuses_bad_input() {
        let list = TodoList::new();
        assert!(run_command(&list, &["add", "report", "15/01/2027", "14:30"]).is_err());
        assert!(run_command(&list, &["add", "report", "2027-01-15", "25:00"]).is_err());
        assert!(run_command(&list, &["add", "report"]).is_err());
        assert!(run_command(&list, &["remove", "report"]).is_err());
        assert!(run_command(&list, &["settime", "report", "09:00"]).is_err());
        assert_eq!(run_command(&list, &["list"]).unwrap(), "No items.");
    }

    #[test]
    fn both_handles_share_one_list() {
        let list = TodoList::new();
        let other = list.clone();
        thread::spawn(move || other.add_item("shared", at("2027-01-15 12:00")))
            .join()
            .unwrap();
        assert!(list.remove_item("shared"));
    }
}
