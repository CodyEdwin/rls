//! User and group name lookup from `/etc/passwd` and `/etc/group`.

use std::collections::HashMap;
use std::sync::OnceLock;

fn parse_id_map(path: &str, id_field: usize) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    if let Ok(contents) = std::fs::read_to_string(path) {
        for line in contents.lines() {
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() > id_field {
                if let Ok(id) = fields[id_field].parse::<u32>() {
                    map.entry(id).or_insert_with(|| fields[0].to_string());
                }
            }
        }
    }
    map
}

fn users() -> &'static HashMap<u32, String> {
    static USERS: OnceLock<HashMap<u32, String>> = OnceLock::new();
    USERS.get_or_init(|| parse_id_map("/etc/passwd", 2))
}

fn groups() -> &'static HashMap<u32, String> {
    static GROUPS: OnceLock<HashMap<u32, String>> = OnceLock::new();
    GROUPS.get_or_init(|| parse_id_map("/etc/group", 2))
}

pub fn user_name(uid: u32) -> Option<&'static str> {
    users().get(&uid).map(String::as_str)
}

pub fn group_name(gid: u32) -> Option<&'static str> {
    groups().get(&gid).map(String::as_str)
}
