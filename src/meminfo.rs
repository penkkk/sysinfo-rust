use std::fs;

struct MemInfo {
    total: u64,
    free: u64,
    available: u64
}

fn parse_mem(name: &str, val: &str, obj: &mut MemInfo) {
    if let Some(number) = val.split_whitespace().next() {
        match number.parse::<u64>() {
            Ok(val) => match name {
                "MemTotal" => obj.total = val,
                "MemFree" => obj.free = val,
                "MemAvailable" => obj.available = val,
                _ => {}
            }
            Err(err) => eprintln!("Не удалось прочитать {name}: {err}")
        }
    }
}

pub fn get_meminfo() {
    let mut mem_info = MemInfo {
        total: 0,
        free: 0,
        available: 0
    };

    let content = fs::read_to_string("/proc/meminfo").expect("Ошибка получения");

    for line in content.lines() {
        let (key, val) = line.split_once(":").unwrap();
        if key == "MemTotal" {
            let val = val.trim();
            println!("{:<24} {}", "Total", val);
            parse_mem(key, val, &mut mem_info);
        }
        else if key == "MemFree" { 
            let val = val.trim();
            println!("{:<24} {}", "Free", val);
            parse_mem(key, val, &mut mem_info);
        }
        else if key == "MemAvailable" {
            let val = val.trim();
            println!("{:<24} {}", "Available", val);
            parse_mem(key, val, &mut mem_info);
        }
    }

    let used_memory: u64 = mem_info.total - mem_info.available;
    let percent = (used_memory * 100)/mem_info.total;

    println!("{:<24} {}%", "Usage", percent)


}
