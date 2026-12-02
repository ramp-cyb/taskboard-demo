//! The tasks, kept in memory only: every start begins with the same three seeded tasks (DS-1).

use std::fmt::Write as _;
use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, Timelike, Utc};
use serde::{Serialize, Serializer};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn name(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }

    /// Reads a priority as JsonStringEnumConverter does: its name in any case, or its number.
    pub fn from_json(value: &Value) -> Option<Priority> {
        match value {
            Value::String(s) => {
                let s = s.trim();
                if s.eq_ignore_ascii_case("low") {
                    Some(Priority::Low)
                } else if s.eq_ignore_ascii_case("medium") {
                    Some(Priority::Medium)
                } else if s.eq_ignore_ascii_case("high") {
                    Some(Priority::High)
                } else {
                    s.parse::<i64>().ok().and_then(Priority::from_number)
                }
            }
            Value::Number(n) => n.as_i64().and_then(Priority::from_number),
            _ => None,
        }
    }

    fn from_number(n: i64) -> Option<Priority> {
        match n {
            0 => Some(Priority::Low),
            1 => Some(Priority::Medium),
            2 => Some(Priority::High),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub id: i32,
    pub title: String,
    pub priority: Priority,
    pub is_done: bool,
    #[serde(serialize_with = "serialize_created")]
    pub created_at: DateTime<Utc>,
}

fn serialize_created<S: Serializer>(time: &DateTime<Utc>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&json_time(time))
}

/// The current UTC time, cut to .NET's 100 ns ticks.
pub fn now() -> DateTime<Utc> {
    let n = Utc::now();
    n.with_nanosecond(n.nanosecond() / 100 * 100).unwrap_or(n)
}

/// How System.Text.Json writes a UTC DateTime: up to seven fractional digits, trailing zeros left out.
pub fn json_time(time: &DateTime<Utc>) -> String {
    let base = time.format("%Y-%m-%dT%H:%M:%S");
    let ticks = time.nanosecond() / 100;
    if ticks == 0 {
        format!("{base}Z")
    } else {
        let fraction = format!("{ticks:07}");
        format!("{base}.{}Z", fraction.trim_end_matches('0'))
    }
}

/// .NET's round-trip format "o" for a UTC DateTime: always seven fractional digits.
pub fn round_trip(time: &DateTime<Utc>) -> String {
    format!("{}.{:07}Z", time.format("%Y-%m-%dT%H:%M:%S"), time.nanosecond() / 100)
}

/// The body of POST /api/tasks.
pub struct NewTask {
    pub title: Option<String>,
    pub priority: Priority,
}

impl NewTask {
    /// Reads the body as ASP.NET Core's web JSON defaults do: property names in any case, a missing
    /// priority is Medium, a missing or null title is left for the store to fail on. Err means 400.
    pub fn parse(body: &[u8]) -> Result<NewTask, ()> {
        let value: Value = serde_json::from_slice(body).map_err(|_| ())?;
        let Value::Object(map) = value else { return Err(()) };
        let mut request = NewTask { title: None, priority: Priority::Medium };
        for (key, value) in &map {
            if key.eq_ignore_ascii_case("title") {
                request.title = match value {
                    Value::Null => None,
                    Value::String(s) => Some(s.clone()),
                    _ => return Err(()),
                };
            } else if key.eq_ignore_ascii_case("priority") {
                request.priority = Priority::from_json(value).ok_or(())?;
            }
        }
        Ok(request)
    }
}

struct Inner {
    tasks: Vec<TaskItem>,
    next_id: i32,
}

/// Keeps tasks in memory; they are lost when the server stops.
pub struct TaskStore {
    inner: Mutex<Inner>,
}

impl Default for TaskStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskStore {
    pub fn new() -> Self {
        let store = Self { inner: Mutex::new(Inner { tasks: Vec::new(), next_id: 1 }) };
        store.add(Some("Prepare the client demo"), Priority::High);
        store.add(Some("Review open pull requests"), Priority::Medium);
        store.add(Some("Update the README"), Priority::Low);
        store
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn list(&self, search: Option<&str>, status: Option<&str>) -> Vec<TaskItem> {
        let inner = self.lock();
        let search = search.filter(|s| !s.trim().is_empty());
        let done_filter = match status {
            Some(s) if s.eq_ignore_ascii_case("active") => Some(false),
            Some(s) if s.eq_ignore_ascii_case("completed") => Some(true),
            _ => None,
        };
        let mut result: Vec<TaskItem> = inner
            .tasks
            .iter()
            .filter(|t| search.map_or(true, |s| contains_ignore_case(&t.title, s)))
            .filter(|t| done_filter.map_or(true, |done| t.is_done == done))
            .cloned()
            .collect();
        result.sort_by_key(|t| t.id);
        result
    }

    pub fn get(&self, id: i32) -> Option<TaskItem> {
        self.lock().tasks.iter().find(|t| t.id == id).cloned()
    }

    /// None when there is no title. The id is used up all the same, as in the old store.
    pub fn add(&self, title: Option<&str>, priority: Priority) -> Option<TaskItem> {
        let mut inner = self.lock();
        let id = inner.next_id;
        inner.next_id += 1;
        let task = TaskItem { id, title: title?.trim().to_string(), priority, is_done: false, created_at: now() };
        inner.tasks.push(task.clone());
        Some(task)
    }

    pub fn toggle(&self, id: i32) -> Option<TaskItem> {
        let mut inner = self.lock();
        let task = inner.tasks.iter_mut().find(|t| t.id == id)?;
        task.is_done = !task.is_done;
        Some(task.clone())
    }

    pub fn delete(&self, id: i32) -> bool {
        let mut inner = self.lock();
        let before = inner.tasks.len();
        inner.tasks.retain(|t| t.id != id);
        inner.tasks.len() != before
    }

    /// The CSV export, with CRLF line ends as the old system writes on Windows (Q-4).
    pub fn export(&self) -> String {
        let inner = self.lock();
        let mut tasks: Vec<&TaskItem> = inner.tasks.iter().collect();
        tasks.sort_by_key(|t| t.id);
        let mut out = String::from("Id,Title,Priority,Done,Created\r\n");
        for t in tasks {
            let done = if t.is_done { "True" } else { "False" };
            let _ = write!(out, "{},{},{},{},{}\r\n", t.id, encode_csv(&t.title), t.priority.name(), done, round_trip(&t.created_at));
        }
        out
    }
}

fn encode_csv(field: &str) -> String {
    if field.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Ordinal ignore-case, as .NET compares: each character by its simple upper-case form.
fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    let fold = |s: &str| -> Vec<char> {
        s.chars()
            .map(|c| {
                let mut upper = c.to_uppercase();
                match (upper.next(), upper.next()) {
                    (Some(u), None) => u,
                    _ => c,
                }
            })
            .collect()
    };
    let (h, n) = (fold(haystack), fold(needle));
    n.is_empty() || h.windows(n.len()).any(|w| w == n.as_slice())
}
