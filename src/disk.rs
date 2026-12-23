use std::{io, process::Command};

pub fn get_diskinfo() -> io::Result<()> {
    let status = Command::new("df")
        .args([
            "--local",
            "--human-readable",
            "--output=target,size,avail,pcent",
            "--exclude-type=tmpfs",
            "--exclude-type=devtmpfs",
            "--exclude-type=ramfs",
            "--exclude-type=squashfs",
            "--exclude-type=efivarfs",
        ])
        .status()?;

    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("df: {status}")))
    }
}
