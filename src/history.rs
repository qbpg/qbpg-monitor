use std::{
    collections::VecDeque,
    env, fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

pub type Point = (u64, Option<f64>, Option<f64>);

fn directory() -> io::Result<PathBuf> {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|value| value.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .map(|path| path.join("qbpg-monitor"))
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
}

pub fn export(rows: &VecDeque<Point>, json: bool) -> io::Result<PathBuf> {
    let extension = if json { "json" } else { "csv" };
    save("history", extension, |file| {
        if json {
            let objects = rows
                .iter()
                .map(|(timestamp, cpu, memory)| {
                    serde_json::json!({
                        "timestamp": timestamp, "cpu_percent": cpu, "memory_percent": memory,
                    })
                })
                .collect::<Vec<_>>();
            serde_json::to_writer_pretty(file, &objects)?;
        } else {
            writeln!(file, "timestamp,cpu_percent,memory_percent")?;
            for (timestamp, cpu, memory) in rows {
                let number = |value: &Option<f64>| {
                    value.map(|value| format!("{value:.2}")).unwrap_or_default()
                };
                writeln!(file, "{timestamp},{},{}", number(cpu), number(memory))?;
            }
        }
        Ok(())
    })
}

pub fn export_logs(rows: impl IntoIterator<Item = String>) -> io::Result<PathBuf> {
    save("journal", "txt", |file| {
        for row in rows {
            writeln!(file, "{row}")?;
        }
        Ok(())
    })
}

fn save(
    prefix: &str,
    extension: &str,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<PathBuf> {
    let directory = directory()?;
    fs::create_dir_all(&directory)?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = directory.join(format!("{prefix}-{timestamp}.{extension}"));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&path)?;
    let result = write(&mut file).and_then(|()| file.sync_all());
    if let Err(error) = result {
        let _ = fs::remove_file(&path);
        return Err(error);
    }
    Ok(path)
}
