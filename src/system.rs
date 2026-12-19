use std::{fs};

pub fn get_hostname() -> String {
    let content = fs::read_to_string("/etc/hostname").expect("Ошибка получения");
    content.trim().to_string()
}

pub fn get_os_release() -> String {
    let content = fs::read_to_string("/etc/os-release").expect("Ошибка получения");
    
    for line in content.lines() {
        if line.starts_with("PRETTY_NAME=") {
            let (_, value) = line.split_once("=").unwrap();
            return value.trim_matches('"').to_string();
        }
    }

    String::from("Unknown OS")
}

pub fn get_kernel() -> String {
    let content = fs::read_to_string("/proc/sys/kernel/osrelease").expect("Ошибка получения");
    content.trim().to_string()
}

pub fn get_uptime() -> f64 {
    let content = fs::read_to_string("/proc/uptime").expect("Ошибка получения");

    let (val, _) = content.split_once(" ").unwrap();
    let result: f64 = val.parse().unwrap();
    result
}
