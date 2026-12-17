use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;

const PAGE: &str = include_str!("../static/index.html");
const SQLITE_OK: c_int = 0;
const SQLITE_ROW: c_int = 100;

#[repr(C)]
struct Sqlite3 {
    _private: [u8; 0],
}
#[repr(C)]
struct Sqlite3Stmt {
    _private: [u8; 0],
}

#[link(name = "sqlite3")]
unsafe extern "C" {
    fn sqlite3_open(filename: *const c_char, db: *mut *mut Sqlite3) -> c_int;
    fn sqlite3_close(db: *mut Sqlite3) -> c_int;
    fn sqlite3_exec(
        db: *mut Sqlite3,
        sql: *const c_char,
        callback: Option<
            unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int,
        >,
        data: *mut c_void,
        error: *mut *mut c_char,
    ) -> c_int;
    fn sqlite3_prepare_v2(
        db: *mut Sqlite3,
        sql: *const c_char,
        bytes: c_int,
        statement: *mut *mut Sqlite3Stmt,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_step(statement: *mut Sqlite3Stmt) -> c_int;
    fn sqlite3_column_text(statement: *mut Sqlite3Stmt, column: c_int) -> *const u8;
    fn sqlite3_finalize(statement: *mut Sqlite3Stmt) -> c_int;
}

#[derive(Debug)]
struct Outcome {
    name: String,
    note: String,
    probability: u8,
    parent: Option<usize>,
}
#[derive(Debug)]
struct Bet {
    id: i64,
    created_at: String,
    belief: String,
    outcomes: Vec<Outcome>,
}
#[derive(Debug)]
struct BackcastPlan {
    id: i64,
    created_at: String,
    future: String,
    target_date: String,
    steps: Vec<String>,
}
#[derive(Debug)]
struct Premortem {
    id: i64,
    created_at: String,
    scenario: String,
    horizon: String,
    failure: String,
    causes: Vec<(String, String)>,
}

fn main() -> std::io::Result<()> {
    let address =
        std::env::var("THINKING_BETS_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let database =
        std::env::var("THINKING_BETS_DATABASE").unwrap_or_else(|_| "thinking-bets.sqlite3".into());
    initialize_database(&database).map_err(std::io::Error::other)?;
    let listener = TcpListener::bind(&address)?;
    println!("Thinking Bets is listening at http://{address}");

    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream, &database) {
                    eprintln!("request failed: {error}");
                }
            }
            Err(error) => eprintln!("connection failed: {error}"),
        }
    }
    Ok(())
}

fn open_database(path: &str) -> Result<*mut Sqlite3, String> {
    let filename =
        CString::new(path).map_err(|_| "Database path contains a null byte".to_owned())?;
    let mut db = std::ptr::null_mut();
    let result = unsafe { sqlite3_open(filename.as_ptr(), &mut db) };
    if result != SQLITE_OK {
        return Err(format!("Could not open SQLite database (code {result})"));
    }
    Ok(db)
}

fn initialize_database(path: &str) -> Result<(), String> {
    if let Some(parent) = Path::new(path)
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create database directory: {error}"))?;
    }
    let db = open_database(path)?;
    let sql = CString::new("PRAGMA foreign_keys = ON; CREATE TABLE IF NOT EXISTS bets (id INTEGER PRIMARY KEY, belief TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))); CREATE TABLE IF NOT EXISTS outcomes (id INTEGER PRIMARY KEY, bet_id INTEGER NOT NULL REFERENCES bets(id) ON DELETE CASCADE, name TEXT NOT NULL, probability INTEGER NOT NULL CHECK(probability BETWEEN 0 AND 100), parent_id INTEGER REFERENCES outcomes(id) ON DELETE CASCADE); CREATE INDEX IF NOT EXISTS outcomes_bet_id ON outcomes(bet_id); CREATE TABLE IF NOT EXISTS backcast_plans (id INTEGER PRIMARY KEY, future TEXT NOT NULL, target_date TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))); CREATE TABLE IF NOT EXISTS backcast_steps (id INTEGER PRIMARY KEY, plan_id INTEGER NOT NULL REFERENCES backcast_plans(id) ON DELETE CASCADE, position INTEGER NOT NULL, description TEXT NOT NULL); CREATE INDEX IF NOT EXISTS backcast_steps_plan_id ON backcast_steps(plan_id, position); CREATE TABLE IF NOT EXISTS premortems (id INTEGER PRIMARY KEY, scenario TEXT NOT NULL, horizon TEXT NOT NULL, failure TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))); CREATE TABLE IF NOT EXISTS premortem_causes (id INTEGER PRIMARY KEY, premortem_id INTEGER NOT NULL REFERENCES premortems(id) ON DELETE CASCADE, position INTEGER NOT NULL, cause TEXT NOT NULL, response TEXT NOT NULL); CREATE INDEX IF NOT EXISTS premortem_causes_review_id ON premortem_causes(premortem_id, position);").unwrap();
    let result = unsafe {
        sqlite3_exec(
            db,
            sql.as_ptr(),
            None,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    let mut migration_result = SQLITE_OK;
    if result == SQLITE_OK {
        let pragma = CString::new("PRAGMA table_info(outcomes);").unwrap();
        let mut statement = std::ptr::null_mut();
        let prepared = unsafe {
            sqlite3_prepare_v2(
                db,
                pragma.as_ptr(),
                -1,
                &mut statement,
                std::ptr::null_mut(),
            )
        };
        if prepared == SQLITE_OK {
            let mut has_parent = false;
            let mut has_note = false;
            while unsafe { sqlite3_step(statement) } == SQLITE_ROW {
                if column(statement, 1) == "parent_id" {
                    has_parent = true;
                }
                if column(statement, 1) == "note" {
                    has_note = true;
                }
            }
            unsafe {
                sqlite3_finalize(statement);
            }
            if !has_parent {
                let migration = CString::new(
                    "ALTER TABLE outcomes ADD COLUMN parent_id INTEGER REFERENCES outcomes(id) ON DELETE CASCADE;",
                )
                .unwrap();
                migration_result = unsafe {
                    sqlite3_exec(
                        db,
                        migration.as_ptr(),
                        None,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
            }
            if migration_result == SQLITE_OK && !has_note {
                let migration =
                    CString::new("ALTER TABLE outcomes ADD COLUMN note TEXT NOT NULL DEFAULT ''; ")
                        .unwrap();
                migration_result = unsafe {
                    sqlite3_exec(
                        db,
                        migration.as_ptr(),
                        None,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
            }
        } else {
            migration_result = prepared;
        }
    }
    unsafe {
        sqlite3_close(db);
    }
    if result == SQLITE_OK && migration_result == SQLITE_OK {
        Ok(())
    } else {
        Err(format!(
            "Could not initialize SQLite database (code {})",
            if result != SQLITE_OK {
                result
            } else {
                migration_result
            }
        ))
    }
}

fn sql_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn save_bet(path: &str, id: Option<i64>, belief: &str, outcomes: &[Outcome]) -> Result<(), String> {
    let db = open_database(path)?;
    let mut sql = String::from("PRAGMA foreign_keys = ON; BEGIN;");
    if let Some(id) = id {
        sql.push_str(&format!(
            "UPDATE bets SET belief={} WHERE id={id}; DELETE FROM outcomes WHERE bet_id={id};",
            sql_quote(belief)
        ));
    } else {
        sql.push_str(&format!(
            "INSERT INTO bets (belief) VALUES ({});",
            sql_quote(belief)
        ));
    }
    for outcome in outcomes {
        let bet_id = id
            .map(|value| value.to_string())
            .unwrap_or_else(|| "(SELECT max(id) FROM bets)".into());
        let parent = outcome.parent.map(|parent| format!("(SELECT id FROM outcomes WHERE bet_id={bet_id} ORDER BY id LIMIT 1 OFFSET {parent})")).unwrap_or_else(|| "NULL".into());
        sql.push_str(&format!("INSERT INTO outcomes (bet_id, name, probability, parent_id, note) VALUES ({bet_id}, {}, {}, {parent}, {});", sql_quote(&outcome.name), outcome.probability, sql_quote(&outcome.note)));
    }
    sql.push_str("COMMIT;");
    let sql = CString::new(sql).map_err(|_| "Invalid bet text".to_owned())?;
    let result = unsafe {
        sqlite3_exec(
            db,
            sql.as_ptr(),
            None,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    unsafe {
        sqlite3_close(db);
    }
    if result == SQLITE_OK {
        Ok(())
    } else {
        Err(format!("Could not save bet (SQLite code {result})"))
    }
}

fn column(statement: *mut Sqlite3Stmt, index: c_int) -> String {
    let value = unsafe { sqlite3_column_text(statement, index) };
    if value.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(value.cast()).to_string_lossy().into_owned() }
    }
}

fn read_bets(path: &str, only_id: Option<i64>) -> Result<Vec<Bet>, String> {
    let db = open_database(path)?;
    let sql = match only_id {
        Some(id) => format!("SELECT b.id, b.created_at, b.belief, o.id, o.parent_id, o.name, o.probability, o.note FROM bets b LEFT JOIN outcomes o ON o.bet_id=b.id WHERE b.id={id} ORDER BY b.id DESC, o.id ASC"),
        None => "SELECT b.id, b.created_at, b.belief, o.id, o.parent_id, o.name, o.probability, o.note FROM bets b LEFT JOIN outcomes o ON o.bet_id=b.id ORDER BY b.id DESC, o.id ASC".to_owned(),
    };
    let sql = CString::new(sql).unwrap();
    let mut statement = std::ptr::null_mut();
    let prepared =
        unsafe { sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut()) };
    if prepared != SQLITE_OK {
        unsafe {
            sqlite3_close(db);
        }
        return Err(format!(
            "Could not read saved bets (SQLite code {prepared})"
        ));
    }
    let mut bets: Vec<Bet> = Vec::new();
    let mut raw: Vec<Vec<(i64, Option<i64>, String, u8, String)>> = Vec::new();
    loop {
        let result = unsafe { sqlite3_step(statement) };
        if result != SQLITE_ROW {
            break;
        }
        let id: i64 = column(statement, 0).parse().unwrap_or_default();
        if bets.last().is_none_or(|bet| bet.id != id) {
            bets.push(Bet {
                id,
                created_at: column(statement, 1),
                belief: column(statement, 2),
                outcomes: Vec::new(),
            });
            raw.push(Vec::new());
        }
        let id_text = column(statement, 3);
        let name = column(statement, 5);
        if !name.is_empty() {
            let parent = column(statement, 4).parse().ok();
            raw.last_mut().unwrap().push((
                id_text.parse().unwrap_or_default(),
                parent,
                name,
                column(statement, 6).parse().unwrap_or_default(),
                column(statement, 7),
            ));
        }
    }
    for (bet, rows) in bets.iter_mut().zip(raw) {
        let positions: std::collections::HashMap<i64, usize> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.0, index))
            .collect();
        for (_, parent_id, name, probability, note) in rows {
            let parent = parent_id.and_then(|parent_id| positions.get(&parent_id).copied());
            bet.outcomes.push(Outcome {
                name,
                note,
                probability,
                parent,
            });
        }
    }
    unsafe {
        sqlite3_finalize(statement);
        sqlite3_close(db);
    }
    Ok(bets)
}

fn save_backcast(
    path: &str,
    id: Option<i64>,
    future: &str,
    target_date: &str,
    steps: &[String],
) -> Result<(), String> {
    let db = open_database(path)?;
    let mut sql = String::from("PRAGMA foreign_keys = ON; BEGIN;");
    if let Some(id) = id {
        sql.push_str(&format!("UPDATE backcast_plans SET future={}, target_date={} WHERE id={id}; DELETE FROM backcast_steps WHERE plan_id={id};", sql_quote(future), sql_quote(target_date)));
    } else {
        sql.push_str(&format!(
            "INSERT INTO backcast_plans (future, target_date) VALUES ({}, {});",
            sql_quote(future),
            sql_quote(target_date)
        ));
    }
    for (position, step) in steps.iter().enumerate() {
        let plan_id = id
            .map(|value| value.to_string())
            .unwrap_or_else(|| "(SELECT max(id) FROM backcast_plans)".into());
        sql.push_str(&format!("INSERT INTO backcast_steps (plan_id, position, description) VALUES ({plan_id}, {position}, {});", sql_quote(step)));
    }
    sql.push_str("COMMIT;");
    let sql = CString::new(sql).map_err(|_| "Invalid Backcasting text".to_owned())?;
    let result = unsafe {
        sqlite3_exec(
            db,
            sql.as_ptr(),
            None,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    unsafe {
        sqlite3_close(db);
    }
    if result == SQLITE_OK {
        Ok(())
    } else {
        Err(format!(
            "Could not save Backcasting plan (SQLite code {result})"
        ))
    }
}

fn read_backcasts(path: &str, only_id: Option<i64>) -> Result<Vec<BackcastPlan>, String> {
    let db = open_database(path)?;
    let sql = match only_id {
        Some(id) => format!("SELECT p.id, p.created_at, p.future, p.target_date, s.description FROM backcast_plans p LEFT JOIN backcast_steps s ON s.plan_id=p.id WHERE p.id={id} ORDER BY p.id DESC, s.position ASC"),
        None => "SELECT p.id, p.created_at, p.future, p.target_date, s.description FROM backcast_plans p LEFT JOIN backcast_steps s ON s.plan_id=p.id ORDER BY p.id DESC, s.position ASC".to_owned(),
    };
    let sql = CString::new(sql).unwrap();
    let mut statement = std::ptr::null_mut();
    let prepared =
        unsafe { sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut()) };
    if prepared != SQLITE_OK {
        unsafe {
            sqlite3_close(db);
        }
        return Err(format!(
            "Could not read Backcasting plans (SQLite code {prepared})"
        ));
    }
    let mut plans: Vec<BackcastPlan> = Vec::new();
    loop {
        if unsafe { sqlite3_step(statement) } != SQLITE_ROW {
            break;
        }
        let id = column(statement, 0).parse().unwrap_or_default();
        if plans.last().is_none_or(|plan| plan.id != id) {
            plans.push(BackcastPlan {
                id,
                created_at: column(statement, 1),
                future: column(statement, 2),
                target_date: column(statement, 3),
                steps: Vec::new(),
            });
        }
        let step = column(statement, 4);
        if !step.is_empty() {
            plans.last_mut().unwrap().steps.push(step);
        }
    }
    unsafe {
        sqlite3_finalize(statement);
        sqlite3_close(db);
    }
    Ok(plans)
}

fn save_premortem(
    path: &str,
    id: Option<i64>,
    scenario: &str,
    horizon: &str,
    failure: &str,
    causes: &[(String, String)],
) -> Result<(), String> {
    let db = open_database(path)?;
    let mut sql = String::from("PRAGMA foreign_keys = ON; BEGIN;");
    if let Some(id) = id {
        sql.push_str(&format!("UPDATE premortems SET scenario={}, horizon={}, failure={} WHERE id={id}; DELETE FROM premortem_causes WHERE premortem_id={id};", sql_quote(scenario), sql_quote(horizon), sql_quote(failure)));
    } else {
        sql.push_str(&format!(
            "INSERT INTO premortems (scenario, horizon, failure) VALUES ({}, {}, {});",
            sql_quote(scenario),
            sql_quote(horizon),
            sql_quote(failure)
        ));
    }
    for (position, (cause, response)) in causes.iter().enumerate() {
        let review_id = id
            .map(|value| value.to_string())
            .unwrap_or_else(|| "(SELECT max(id) FROM premortems)".into());
        sql.push_str(&format!("INSERT INTO premortem_causes (premortem_id, position, cause, response) VALUES ({review_id}, {position}, {}, {});", sql_quote(cause), sql_quote(response)));
    }
    sql.push_str("COMMIT;");
    let sql = CString::new(sql).map_err(|_| "Invalid Premortem text".to_owned())?;
    let result = unsafe {
        sqlite3_exec(
            db,
            sql.as_ptr(),
            None,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    unsafe {
        sqlite3_close(db);
    }
    if result == SQLITE_OK {
        Ok(())
    } else {
        Err(format!("Could not save Premortem (SQLite code {result})"))
    }
}

fn read_premortems(path: &str, only_id: Option<i64>) -> Result<Vec<Premortem>, String> {
    let db = open_database(path)?;
    let sql = match only_id {
        Some(id) => format!("SELECT p.id, p.created_at, p.scenario, p.horizon, p.failure, c.cause, c.response FROM premortems p LEFT JOIN premortem_causes c ON c.premortem_id=p.id WHERE p.id={id} ORDER BY p.id DESC, c.position ASC"),
        None => "SELECT p.id, p.created_at, p.scenario, p.horizon, p.failure, c.cause, c.response FROM premortems p LEFT JOIN premortem_causes c ON c.premortem_id=p.id ORDER BY p.id DESC, c.position ASC".to_owned(),
    };
    let sql = CString::new(sql).unwrap();
    let mut statement = std::ptr::null_mut();
    let prepared =
        unsafe { sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut()) };
    if prepared != SQLITE_OK {
        unsafe {
            sqlite3_close(db);
        }
        return Err(format!(
            "Could not read Premortems (SQLite code {prepared})"
        ));
    }
    let mut reviews: Vec<Premortem> = Vec::new();
    loop {
        if unsafe { sqlite3_step(statement) } != SQLITE_ROW {
            break;
        }
        let id = column(statement, 0).parse().unwrap_or_default();
        if reviews.last().is_none_or(|review| review.id != id) {
            reviews.push(Premortem {
                id,
                created_at: column(statement, 1),
                scenario: column(statement, 2),
                horizon: column(statement, 3),
                failure: column(statement, 4),
                causes: Vec::new(),
            });
        }
        let cause = column(statement, 5);
        if !cause.is_empty() {
            reviews
                .last_mut()
                .unwrap()
                .causes
                .push((cause, column(statement, 6)));
        }
    }
    unsafe {
        sqlite3_finalize(statement);
        sqlite3_close(db);
    }
    Ok(reviews)
}

fn parse_premortem_form(
    body: &str,
) -> Result<(String, String, String, Vec<(String, String)>), String> {
    let mut scenario = String::new();
    let mut horizon = String::new();
    let mut failure = String::new();
    let mut causes: Vec<String> = Vec::new();
    let mut responses: Vec<String> = Vec::new();
    for field in body.split('&').filter(|field| !field.is_empty()) {
        let (key, value) = field.split_once('=').unwrap_or((field, ""));
        let key = url_decode(key)?;
        let value = url_decode(value)?;
        match key.as_str() {
            "scenario" => scenario = value,
            "horizon" => horizon = value,
            "failure" => failure = value,
            _ => {
                if let Some(index) = key
                    .strip_prefix("cause_")
                    .and_then(|v| v.parse::<usize>().ok())
                {
                    if index >= 100 {
                        return Err("Too many causes".into());
                    }
                    causes.resize(index + 1, String::new());
                    causes[index] = value.clone();
                }
                if let Some(index) = key
                    .strip_prefix("response_")
                    .and_then(|v| v.parse::<usize>().ok())
                {
                    if index >= 100 {
                        return Err("Too many causes".into());
                    }
                    responses.resize(index + 1, String::new());
                    responses[index] = value;
                }
            }
        }
    }
    let scenario = scenario.trim().to_owned();
    let horizon = horizon.trim().to_owned();
    let failure = failure.trim().to_owned();
    if scenario.is_empty() || scenario.len() > 280 {
        return Err("Decision or plan must contain 1 to 280 characters".into());
    }
    if horizon.is_empty() || horizon.len() > 100 {
        return Err("Time horizon must contain 1 to 100 characters".into());
    }
    if failure.is_empty() || failure.len() > 1000 {
        return Err("Imagined failure must contain 1 to 1000 characters".into());
    }
    if causes.is_empty() || causes.len() > 30 || causes.len() != responses.len() {
        return Err("Add between 1 and 30 complete causes".into());
    }
    let mut result = Vec::new();
    for (cause, response) in causes.into_iter().zip(responses) {
        let cause = cause.trim().to_owned();
        let response = response.trim().to_owned();
        if cause.is_empty() || cause.len() > 300 || response.is_empty() || response.len() > 500 {
            return Err(
                "Each cause (1 to 300 characters) needs a response (1 to 500 characters)".into(),
            );
        }
        result.push((cause, response));
    }
    Ok((scenario, horizon, failure, result))
}

fn encode_premortems(reviews: &[Premortem]) -> String {
    let mut response = String::new();
    for review in reviews {
        response.push_str(&format!(
            "M\t{}\t{}\t{}\t{}\t{}\n",
            review.id,
            hex(&review.created_at),
            hex(&review.scenario),
            hex(&review.horizon),
            hex(&review.failure)
        ));
        for (cause, mitigation) in &review.causes {
            response.push_str(&format!("R\t{}\t{}\n", hex(cause), hex(mitigation)));
        }
    }
    response
}

fn encode_backcasts(plans: &[BackcastPlan]) -> String {
    let mut response = String::new();
    for plan in plans {
        response.push_str(&format!(
            "P\t{}\t{}\t{}\t{}\n",
            plan.id,
            hex(&plan.created_at),
            hex(&plan.future),
            hex(&plan.target_date)
        ));
        for step in &plan.steps {
            response.push_str(&format!("S\t{}\n", hex(step)));
        }
    }
    response
}

fn parse_backcast_form(body: &str) -> Result<(String, String, Vec<String>), String> {
    let mut future = String::new();
    let mut target_date = String::new();
    let mut steps = Vec::new();
    for field in body.split('&').filter(|field| !field.is_empty()) {
        let (key, value) = field.split_once('=').unwrap_or((field, ""));
        let key = url_decode(key)?;
        let value = url_decode(value)?;
        if key == "future" {
            future = value;
        } else if key == "target_date" {
            target_date = value;
        } else if let Some(index) = key
            .strip_prefix("step_")
            .and_then(|value| value.parse::<usize>().ok())
        {
            if index >= 100 {
                return Err("Too many steps".into());
            }
            steps.resize(index + 1, String::new());
            steps[index] = value;
        }
    }
    let future = future.trim().to_owned();
    if future.is_empty() || future.len() > 280 {
        return Err("Desired future must contain 1 to 280 characters".into());
    }
    if target_date.len() != 10
        || !target_date.as_bytes().get(4).is_some_and(|b| *b == b'-')
        || !target_date.as_bytes().get(7).is_some_and(|b| *b == b'-')
        || !target_date
            .chars()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return Err("Choose a valid target date".into());
    }
    let year: u16 = target_date[0..4].parse().unwrap_or_default();
    let month: u8 = target_date[5..7].parse().unwrap_or_default();
    let day: u8 = target_date[8..10].parse().unwrap_or_default();
    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => 0,
    };
    if day == 0 || day > days_in_month {
        return Err("Choose a valid target date".into());
    }
    if steps.is_empty() || steps.len() > 30 {
        return Err("Add between 1 and 30 steps".into());
    }
    for step in &mut steps {
        *step = step.trim().to_owned();
        if step.is_empty() || step.len() > 300 {
            return Err("Each step must contain 1 to 300 characters".into());
        }
    }
    Ok((future, target_date, steps))
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn encode_bets(bets: &[Bet]) -> String {
    let mut response = String::new();
    for bet in bets {
        response.push_str(&format!(
            "B\t{}\t{}\t{}\n",
            bet.id,
            hex(&bet.created_at),
            hex(&bet.belief)
        ));
        for outcome in &bet.outcomes {
            response.push_str(&format!(
                "O\t{}\t{}\t{}\t{}\n",
                hex(&outcome.name),
                outcome
                    .parent
                    .map(|parent| parent.to_string())
                    .unwrap_or_default(),
                outcome.probability,
                hex(&outcome.note)
            ));
        }
    }
    response
}

fn parse_form(body: &str) -> Result<(String, Vec<Outcome>), String> {
    let mut belief = None;
    let mut names = Vec::new();
    let mut probabilities = Vec::new();
    let mut parents = Vec::new();
    let mut notes = Vec::new();
    for field in body.split('&').filter(|field| !field.is_empty()) {
        let (key, value) = field.split_once('=').unwrap_or((field, ""));
        let key = url_decode(key)?;
        let value = url_decode(value)?;
        if key == "belief" {
            belief = Some(value);
        } else if let Some(index) = key
            .strip_prefix("outcome_")
            .and_then(|value| value.parse::<usize>().ok())
        {
            if index >= 100 {
                return Err("Too many outcomes".into());
            }
            names.resize(index + 1, String::new());
            names[index] = value;
        } else if let Some(index) = key
            .strip_prefix("probability_")
            .and_then(|value| value.parse::<usize>().ok())
        {
            if index >= 100 {
                return Err("Too many outcomes".into());
            }
            probabilities.resize(index + 1, String::new());
            probabilities[index] = value;
        } else if let Some(index) = key
            .strip_prefix("parent_")
            .and_then(|value| value.parse::<usize>().ok())
        {
            if index >= 100 {
                return Err("Too many outcomes".into());
            }
            parents.resize(index + 1, String::new());
            parents[index] = value;
        } else if let Some(index) = key
            .strip_prefix("note_")
            .and_then(|value| value.parse::<usize>().ok())
        {
            if index >= 100 {
                return Err("Too many outcomes".into());
            }
            notes.resize(index + 1, String::new());
            notes[index] = value;
        }
    }
    let belief = belief.unwrap_or_default().trim().to_owned();
    if belief.is_empty() || belief.len() > 280 {
        return Err("Belief must contain 1 to 280 characters".into());
    }
    if names.len() < 2
        || names.len() != probabilities.len()
        || names.len() != parents.len()
        || names.len() != notes.len()
    {
        return Err("Add at least two complete outcomes".into());
    }
    let mut outcomes = Vec::new();
    for (index, ((name, probability), note)) in
        names.into_iter().zip(probabilities).zip(notes).enumerate()
    {
        let name = name.trim().to_owned();
        if name.is_empty() || name.len() > 100 {
            return Err("Each outcome must contain 1 to 100 characters".into());
        }
        if note.len() > 1000 {
            return Err("Each outcome note must contain at most 1000 characters".into());
        }
        let probability: u8 = probability
            .parse()
            .map_err(|_| "Use a whole number from 0 to 100 for each probability".to_owned())?;
        let parent = if parents[index].is_empty() {
            None
        } else {
            Some(
                parents[index]
                    .parse::<usize>()
                    .map_err(|_| "Invalid parent outcome".to_owned())?,
            )
        };
        if parent.is_some_and(|parent| parent >= index) {
            return Err("Outcomes must appear after their parent".into());
        }
        outcomes.push(Outcome {
            name,
            note: note.trim().to_owned(),
            probability,
            parent,
        });
    }
    let groups = sibling_groups(&outcomes);
    if groups.iter().any(|group| {
        group.len() < 2
            || group
                .iter()
                .map(|index| outcomes[*index].probability as u16)
                .sum::<u16>()
                != 100
    }) {
        return Err("Each sibling set must contain at least two outcomes totaling 100%".into());
    }
    Ok((belief, outcomes))
}

fn sibling_groups(outcomes: &[Outcome]) -> Vec<Vec<usize>> {
    let mut groups: Vec<(Option<usize>, Vec<usize>)> = Vec::new();
    for (index, outcome) in outcomes.iter().enumerate() {
        if let Some((_, group)) = groups
            .iter_mut()
            .find(|(parent, _)| *parent == outcome.parent)
        {
            group.push(index);
        } else {
            groups.push((outcome.parent, vec![index]));
        }
    }
    groups.into_iter().map(|(_, group)| group).collect()
}

fn url_decode(value: &str) -> Result<String, String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3])
                    .map_err(|_| "Invalid form encoding".to_owned())?;
                decoded.push(
                    u8::from_str_radix(hex, 16).map_err(|_| "Invalid form encoding".to_owned())?,
                );
                index += 3;
            }
            b'%' => return Err("Invalid form encoding".into()),
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).map_err(|_| "Form data must be UTF-8".into())
}

fn handle_connection(mut stream: TcpStream, database: &str) -> std::io::Result<()> {
    let mut request = Vec::new();
    let mut chunk = [0; 4096];
    let header_end;
    loop {
        let count = stream.read(&mut chunk)?;
        if count == 0 {
            return Ok(());
        }
        request.extend_from_slice(&chunk[..count]);
        if let Some(position) = request.windows(4).position(|window| window == b"\r\n\r\n") {
            header_end = position + 4;
            break;
        }
        if request.len() > 16_384 {
            return respond(
                &mut stream,
                "413 Payload Too Large",
                "text/plain; charset=utf-8",
                "Request headers too large",
            );
        }
    }
    let headers = String::from_utf8_lossy(&request[..header_end]).into_owned();
    let mut lines = headers.lines();
    let mut pieces = lines.next().unwrap_or("").split_whitespace();
    let method = pieces.next().unwrap_or("").to_owned();
    let path = pieces.next().unwrap_or("").to_owned();
    let content_length = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    if content_length > 65_536 {
        return respond(
            &mut stream,
            "413 Payload Too Large",
            "text/plain; charset=utf-8",
            "Request body too large",
        );
    }
    while request.len() < header_end + content_length {
        let count = stream.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..count]);
    }
    let body = String::from_utf8_lossy(
        &request[header_end..request.len().min(header_end + content_length)],
    );
    let route = path.split('?').next().unwrap_or(&path);
    match (method.as_str(), route) {
        ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE),
        ("GET", "/health") => respond(&mut stream, "200 OK", "text/plain; charset=utf-8", "ok"),
        ("GET", "/api/bets") => match read_bets(database, None) {
            Ok(bets) => respond(
                &mut stream,
                "200 OK",
                "text/plain; charset=utf-8",
                &encode_bets(&bets),
            ),
            Err(error) => respond(
                &mut stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                &error,
            ),
        },
        ("GET", _) if route.starts_with("/api/bets/") => {
            let id = route.trim_start_matches("/api/bets/").parse::<i64>().ok();
            match id.map(|id| read_bets(database, Some(id))) {
                Some(Ok(bets)) if !bets.is_empty() => respond(
                    &mut stream,
                    "200 OK",
                    "text/plain; charset=utf-8",
                    &encode_bets(&bets),
                ),
                Some(Ok(_)) | None => respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    "Saved bet not found",
                ),
                Some(Err(error)) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    &error,
                ),
            }
        }
        ("POST", "/api/bets") => match parse_form(&body) {
            Ok((belief, outcomes)) => match save_bet(database, None, &belief, &outcomes) {
                Ok(()) => respond(
                    &mut stream,
                    "201 Created",
                    "text/plain; charset=utf-8",
                    "saved",
                ),
                Err(error) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    &error,
                ),
            },
            Err(error) => respond(
                &mut stream,
                "400 Bad Request",
                "text/plain; charset=utf-8",
                &error,
            ),
        },
        ("POST", _) if route.starts_with("/api/bets/") => {
            let id = route.trim_start_matches("/api/bets/").parse::<i64>().ok();
            match (id, parse_form(&body)) {
                (Some(id), Ok((belief, outcomes))) => {
                    match save_bet(database, Some(id), &belief, &outcomes) {
                        Ok(()) => {
                            respond(&mut stream, "200 OK", "text/plain; charset=utf-8", "saved")
                        }
                        Err(error) => respond(
                            &mut stream,
                            "400 Bad Request",
                            "text/plain; charset=utf-8",
                            &error,
                        ),
                    }
                }
                (_, Err(error)) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    &error,
                ),
                _ => respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    "Saved bet not found",
                ),
            }
        }
        ("GET", "/api/backcasts") => match read_backcasts(database, None) {
            Ok(plans) => respond(
                &mut stream,
                "200 OK",
                "text/plain; charset=utf-8",
                &encode_backcasts(&plans),
            ),
            Err(error) => respond(
                &mut stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                &error,
            ),
        },
        ("GET", _) if route.starts_with("/api/backcasts/") => {
            let id = route
                .trim_start_matches("/api/backcasts/")
                .parse::<i64>()
                .ok();
            match id.map(|id| read_backcasts(database, Some(id))) {
                Some(Ok(plans)) if !plans.is_empty() => respond(
                    &mut stream,
                    "200 OK",
                    "text/plain; charset=utf-8",
                    &encode_backcasts(&plans),
                ),
                Some(Ok(_)) | None => respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    "Backcasting plan not found",
                ),
                Some(Err(error)) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    &error,
                ),
            }
        }
        ("POST", "/api/backcasts") => match parse_backcast_form(&body) {
            Ok((future, target_date, steps)) => {
                match save_backcast(database, None, &future, &target_date, &steps) {
                    Ok(()) => respond(
                        &mut stream,
                        "201 Created",
                        "text/plain; charset=utf-8",
                        "saved",
                    ),
                    Err(error) => respond(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain; charset=utf-8",
                        &error,
                    ),
                }
            }
            Err(error) => respond(
                &mut stream,
                "400 Bad Request",
                "text/plain; charset=utf-8",
                &error,
            ),
        },
        ("POST", _) if route.starts_with("/api/backcasts/") => {
            let id = route
                .trim_start_matches("/api/backcasts/")
                .parse::<i64>()
                .ok();
            match (id, parse_backcast_form(&body)) {
                (Some(id), Ok((future, target_date, steps))) => {
                    match read_backcasts(database, Some(id)) {
                        Ok(plans) if !plans.is_empty() => {
                            match save_backcast(database, Some(id), &future, &target_date, &steps) {
                                Ok(()) => respond(
                                    &mut stream,
                                    "200 OK",
                                    "text/plain; charset=utf-8",
                                    "saved",
                                ),
                                Err(error) => respond(
                                    &mut stream,
                                    "500 Internal Server Error",
                                    "text/plain; charset=utf-8",
                                    &error,
                                ),
                            }
                        }
                        Ok(_) => respond(
                            &mut stream,
                            "404 Not Found",
                            "text/plain; charset=utf-8",
                            "Backcasting plan not found",
                        ),
                        Err(error) => respond(
                            &mut stream,
                            "500 Internal Server Error",
                            "text/plain; charset=utf-8",
                            &error,
                        ),
                    }
                }
                (_, Err(error)) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    &error,
                ),
                _ => respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    "Backcasting plan not found",
                ),
            }
        }
        ("GET", "/api/premortems") => match read_premortems(database, None) {
            Ok(reviews) => respond(
                &mut stream,
                "200 OK",
                "text/plain; charset=utf-8",
                &encode_premortems(&reviews),
            ),
            Err(error) => respond(
                &mut stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                &error,
            ),
        },
        ("GET", _) if route.starts_with("/api/premortems/") => {
            let id = route
                .trim_start_matches("/api/premortems/")
                .parse::<i64>()
                .ok();
            match id.map(|id| read_premortems(database, Some(id))) {
                Some(Ok(reviews)) if !reviews.is_empty() => respond(
                    &mut stream,
                    "200 OK",
                    "text/plain; charset=utf-8",
                    &encode_premortems(&reviews),
                ),
                Some(Ok(_)) | None => respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    "Premortem not found",
                ),
                Some(Err(error)) => respond(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    &error,
                ),
            }
        }
        ("POST", "/api/premortems") => match parse_premortem_form(&body) {
            Ok((scenario, horizon, failure, causes)) => {
                match save_premortem(database, None, &scenario, &horizon, &failure, &causes) {
                    Ok(()) => respond(
                        &mut stream,
                        "201 Created",
                        "text/plain; charset=utf-8",
                        "saved",
                    ),
                    Err(error) => respond(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain; charset=utf-8",
                        &error,
                    ),
                }
            }
            Err(error) => respond(
                &mut stream,
                "400 Bad Request",
                "text/plain; charset=utf-8",
                &error,
            ),
        },
        ("POST", _) if route.starts_with("/api/premortems/") => {
            let id = route
                .trim_start_matches("/api/premortems/")
                .parse::<i64>()
                .ok();
            match (id, parse_premortem_form(&body)) {
                (Some(id), Ok((scenario, horizon, failure, causes))) => {
                    match read_premortems(database, Some(id)) {
                        Ok(reviews) if !reviews.is_empty() => match save_premortem(
                            database,
                            Some(id),
                            &scenario,
                            &horizon,
                            &failure,
                            &causes,
                        ) {
                            Ok(()) => {
                                respond(&mut stream, "200 OK", "text/plain; charset=utf-8", "saved")
                            }
                            Err(error) => respond(
                                &mut stream,
                                "500 Internal Server Error",
                                "text/plain; charset=utf-8",
                                &error,
                            ),
                        },
                        Ok(_) => respond(
                            &mut stream,
                            "404 Not Found",
                            "text/plain; charset=utf-8",
                            "Premortem not found",
                        ),
                        Err(error) => respond(
                            &mut stream,
                            "500 Internal Server Error",
                            "text/plain; charset=utf-8",
                            &error,
                        ),
                    }
                }
                (_, Err(error)) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    &error,
                ),
                _ => respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    "Premortem not found",
                ),
            }
        }
        _ => respond(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            "Not found",
        ),
    }
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &str,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
