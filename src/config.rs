use std::{fs, io::{self, Write}, path::{Path, PathBuf}};

pub fn save_location(dir: &Path) -> io::Result<PathBuf> {
    let path = dir.join("config.ini");
    match fs::File::create_new(&path) {
        Ok(mut file) => file.write_all(include_bytes!("../config.ini"))?,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    let ini = fs::read_to_string(path)?;
    let location = ini.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "save_location").then(|| value.trim())
    }).filter(|v| !v.is_empty()).ok_or_else(|| io::Error::new(
        io::ErrorKind::InvalidData, "config.ini requires a nonempty save_location"
    ))?;
    let saves = dir.join(location);
    fs::create_dir_all(&saves)?;
    Ok(saves)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_defaults_and_respects_edits() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path();
        assert_eq!(save_location(dir)?, dir.join("saves"));
        assert!(dir.join("saves").is_dir());
        let config = dir.join("config.ini");
        fs::write(&config, "save_location = my saves/nested")?;
        assert_eq!(save_location(dir)?, dir.join("my saves/nested"));
        fs::write(config, "save_location= ")?;
        assert!(save_location(dir).is_err());
        Ok(())
    }
}
