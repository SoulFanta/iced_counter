use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "tasks.json";

#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse {
        path: PathBuf,
        backup_path: Option<PathBuf>,
        error: serde_json::Error,
    },
}

pub fn storage_path() -> PathBuf {
    if let Some(proj_dirs) = directories::ProjectDirs::from("com", "example", "TodoApp") {
        return proj_dirs.data_local_dir().join(FILE_NAME);
    }
    PathBuf::from(FILE_NAME)
}

pub fn load_tasks<T>(path: &Path) -> Result<Vec<T>, LoadError>
where
    T: for<'de> Deserialize<'de>,
{
    let content = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(LoadError::Io(err)),
    };

    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    match serde_json::from_str::<Vec<T>>(&content) {
        Ok(tasks) => Ok(tasks),
        Err(error) => {
            // Не даём перезаписать битый файл молча: сохраняем копию для разбора
            let backup = path.with_extension("json.corrupt");
            let backup_path = fs::copy(path, &backup).ok().map(|_| backup);

            Err(LoadError::Parse {
                path: path.to_path_buf(),
                backup_path,
                error,
            })
        }
    }
}

pub fn save_tasks<T>(path: &Path, tasks: &[T]) -> io::Result<()>
where
    T: Serialize,
{
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(tasks).map_err(io::Error::other)?;

    // Пишем во временный файл в той же директории и атомарно заменяем оригинал
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json)?;

    // На Windows rename поверх существующего файла иногда ведёт себя капризно,
    // но в актуальных версиях std::fs::rename работает; при ошибке можно сделать fallback.
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}
