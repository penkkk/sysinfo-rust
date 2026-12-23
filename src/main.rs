mod cpu;
mod disk;
mod system;
mod meminfo;
fn main() {
    println!(r#"
    ____            ___        __
    / ___| _   _ ___|_ _|_ __  / _| ___
    \___ \| | | / __|| || '_ \| |_ / _ \
    ___) | |_| \__ \| || | | |  _| (_) |
    |____/ \__, |___/___|_| |_|_|  \___/
            |___/                  v0.1.0
    "#);
    println!("{:<24} {}", "Hostname", system::get_hostname());
    println!("{:<24} {}", "OS", system::get_os_release());
    println!("{:<24} {}", "Kernel", system::get_kernel());
    system::get_uptime();
    println!("{}", "=".repeat(42));
    meminfo::get_meminfo();
    println!("{}", "=".repeat(42));
    if let Err(err) = cpu::get_cpuinfo() {
        eprintln!("Не удалось прочитать данные CPU: {err}");
    }
    println!("{}", "=".repeat(42));
    if let Err(err) = disk::get_diskinfo() {
        eprintln!("Не удалось прочитать данные дисков: {err}");
    }
}
