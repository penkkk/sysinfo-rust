mod system;

fn main() {
    println!(r#"
    ____            ___        __
    / ___| _   _ ___|_ _|_ __  / _| ___
    \___ \| | | / __|| || '_ \| |_ / _ \
    ___) | |_| \__ \| || | | |  _| (_) |
    |____/ \__, |___/___|_| |_|_|  \___/
            |___/                  v0.1.0
    "#);
    println!("{:<12} {}", "Hostname", system::get_hostname());
    println!("{:<12} {}", "OS", system::get_os_release());
    println!("{:<12} {}", "Kernel", system::get_kernel());
    println!("{:<12} {}", "Uptime", system::get_uptime());
}
