use std::{fs, io, thread, time::Duration};

const SAMPLE_INTERVAL: Duration = Duration::from_millis(200);

struct CpuTimes {
    total: u64,
    idle: u64,
}

impl CpuTimes {
    fn parse(stat: &str) -> io::Result<Self> {
        let fields = stat
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("cpu "))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing CPU counters"))?;

        let times = fields
            .split_whitespace()
            .take(8)
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        let idle = times.get(3).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "missing idle CPU counter")
        })?;

        Ok(Self {
            total: times.iter().sum(),
            idle: idle + times.get(4).copied().unwrap_or_default(),
        })
    }

    fn usage_since(&self, previous: &Self) -> Option<f64> {
        let total = self.total.checked_sub(previous.total)?;
        let idle = self.idle.checked_sub(previous.idle)?;
        let busy = total.checked_sub(idle)?;

        (total > 0).then(|| 100.0 * busy as f64 / total as f64)
    }
}

pub fn get_cpuinfo() -> io::Result<()> {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let model = cpuinfo
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find_map(|(key, value)| {
            let value = value.trim();
            (matches!(key.trim(), "model name" | "cpu model" | "uarch") && !value.is_empty())
                .then_some(value)
        })
        .unwrap_or("Unknown");

    let stat = fs::read_to_string("/proc/stat")?;
    let before = CpuTimes::parse(&stat)?;
    let logical_cpus = stat
        .lines()
        .skip(1)
        .take_while(|line| line.starts_with("cpu"))
        .count();

    thread::sleep(SAMPLE_INTERVAL);
    let after = CpuTimes::parse(&fs::read_to_string("/proc/stat")?)?;

    println!("{:<24} {}", "CPU Model", model);
    println!("{:<24} {}", "Logical CPUs", logical_cpus);
    match after.usage_since(&before) {
        Some(percent) => println!("{:<24} {:.1}%", "CPU Usage", percent),
        None => println!("{:<24} N/A", "CPU Usage"),
    }

    Ok(())
}
