use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use thiserror::Error;

pub const APP_DIR_NAME: &str = "YunyinNovelFactory";
pub const BOOTSTRAP_CONFIG_FILE_NAME: &str = "bootstrap-config.json";
pub const DB_FILE_NAME: &str = "app.sqlite";

#[derive(Debug, Error)]
pub enum BootstrapConfigError {
    #[error("本地数据目录不可用")]
    DataDirectoryUnavailable,
    #[error("文件系统错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
    #[error("数据目录路径不安全: {0}")]
    UnsafePath(String),
}

pub type BootstrapConfigResult<T> = Result<T, BootstrapConfigError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapConfig {
    pub active_data_root: PathBuf,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DataRootValidationResult {
    pub valid: bool,
    pub message: String,
    pub path: String,
    pub exists: bool,
    pub has_existing_data: bool,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SetDataRootInput {
    pub new_path: String,
    pub migrate_existing: bool,
    pub allow_existing_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DataRootSwitchResult {
    pub active_data_root: String,
    pub previous_data_root: String,
    pub migrated: bool,
    pub used_existing_data: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DataRootStatus {
    pub active_data_root: String,
    pub default_data_root: String,
    pub bootstrap_config_path: String,
    pub has_bootstrap_config: bool,
    pub has_app_sqlite: bool,
    pub has_projects_dir: bool,
}

pub struct BootstrapConfigStore {
    default_data_root: PathBuf,
}

impl BootstrapConfigStore {
    pub fn new(default_data_root: impl AsRef<Path>) -> Self {
        Self {
            default_data_root: default_data_root.as_ref().to_path_buf(),
        }
    }

    pub fn default_data_root(&self) -> &Path {
        &self.default_data_root
    }

    pub fn bootstrap_config_path(&self) -> PathBuf {
        self.default_data_root.join(BOOTSTRAP_CONFIG_FILE_NAME)
    }

    pub fn active_data_root(&self) -> BootstrapConfigResult<PathBuf> {
        let path = self.bootstrap_config_path();
        if !path.exists() {
            return Ok(self.default_data_root.clone());
        }

        let config_text = fs::read_to_string(path)?;
        let config: BootstrapConfig = serde_json::from_str(&config_text)?;
        if config.active_data_root.as_os_str().is_empty() {
            return Ok(self.default_data_root.clone());
        }
        Ok(config.active_data_root)
    }

    pub fn validate_data_root_path(
        &self,
        new_path: impl AsRef<Path>,
    ) -> BootstrapConfigResult<DataRootValidationResult> {
        let path = new_path.as_ref();
        let path_text = path.to_string_lossy().trim().to_string();
        if path_text.is_empty() {
            return Ok(invalid_result(path_text, "路径不能为空"));
        }

        let target = PathBuf::from(&path_text);
        if !target.is_absolute() {
            return Ok(invalid_result(path_text, "路径必须是绝对路径"));
        }
        if target.exists() && target.is_file() {
            return Ok(invalid_result(path_text, "路径不能是文件，只能选择目录"));
        }
        if is_root_path(&target) {
            return Ok(invalid_result(path_text, "不能选择系统根目录作为数据目录"));
        }

        let active_root = self.active_data_root()?;
        let comparable_target = match comparable_path(&target) {
            Ok(path) => path,
            Err(error) => {
                return Ok(invalid_result(
                    path_text,
                    format!("路径不可用或父目录不可访问: {error}"),
                ));
            }
        };
        let comparable_active_root = comparable_path(&active_root)?;
        if comparable_target == comparable_active_root {
            return Ok(DataRootValidationResult {
                valid: false,
                message: "新数据目录不能等于当前 activeDataRoot".to_string(),
                path: path_to_display_string(&comparable_target),
                exists: target.exists(),
                has_existing_data: has_existing_yunyin_data(&target),
                is_current: true,
            });
        }

        let projects_root = comparable_active_root.join("projects");
        if comparable_target == projects_root || comparable_target.starts_with(&projects_root) {
            return Ok(invalid_result(
                path_to_display_string(&comparable_target),
                "不能选择当前 activeDataRoot/projects/ 下的目录",
            ));
        }

        if let Err(error) = ensure_path_is_writable_directory_or_parent(&target) {
            return Ok(invalid_result(
                path_to_display_string(&comparable_target),
                format!("目标目录不可写: {error}"),
            ));
        }

        let has_existing_data = has_existing_yunyin_data(&target);
        Ok(DataRootValidationResult {
            valid: true,
            message: if has_existing_data {
                "目标目录已有数据，需要二次确认后才能切换".to_string()
            } else {
                "路径可用".to_string()
            },
            path: path_to_display_string(&comparable_target),
            exists: target.exists(),
            has_existing_data,
            is_current: false,
        })
    }

    pub fn set_data_root(
        &self,
        input: SetDataRootInput,
    ) -> BootstrapConfigResult<DataRootSwitchResult> {
        let validation = self.validate_data_root_path(&input.new_path)?;
        if !validation.valid {
            return Err(BootstrapConfigError::UnsafePath(validation.message));
        }

        let previous_data_root = self.active_data_root()?;
        let target = PathBuf::from(&validation.path);
        let has_existing_data = validation.has_existing_data;

        if has_existing_data && !input.allow_existing_data {
            return Err(BootstrapConfigError::UnsafePath(
                "目标目录已有数据，请确认后再切换".to_string(),
            ));
        }

        if has_existing_data && input.allow_existing_data {
            self.write_bootstrap_config(&target)?;
            return Ok(DataRootSwitchResult {
                active_data_root: path_to_display_string(&target),
                previous_data_root: path_to_display_string(&previous_data_root),
                migrated: false,
                used_existing_data: true,
                message: "已切换到已有数据目录。建议重启应用以确保所有模块使用新目录。".to_string(),
            });
        }

        fs::create_dir_all(&target)?;
        if input.migrate_existing {
            let source_db = previous_data_root.join(DB_FILE_NAME);
            if source_db.exists() {
                fs::copy(source_db, target.join(DB_FILE_NAME))?;
            }

            let source_projects = previous_data_root.join("projects");
            if source_projects.exists() {
                copy_dir_recursive(&source_projects, &target.join("projects"))?;
            } else {
                fs::create_dir_all(target.join("projects"))?;
            }
        } else {
            fs::create_dir_all(target.join("projects"))?;
        }

        self.write_bootstrap_config(&target)?;
        Ok(DataRootSwitchResult {
            active_data_root: path_to_display_string(&target),
            previous_data_root: path_to_display_string(&previous_data_root),
            migrated: input.migrate_existing,
            used_existing_data: false,
            message: "数据目录已切换，建议重启应用以确保所有模块使用新目录。".to_string(),
        })
    }

    pub fn data_root_status(&self) -> BootstrapConfigResult<DataRootStatus> {
        let active_data_root = self.active_data_root()?;
        Ok(DataRootStatus {
            has_app_sqlite: active_data_root.join(DB_FILE_NAME).exists(),
            has_projects_dir: active_data_root.join("projects").is_dir(),
            active_data_root: path_to_display_string(&active_data_root),
            default_data_root: path_to_display_string(&self.default_data_root),
            bootstrap_config_path: path_to_display_string(&self.bootstrap_config_path()),
            has_bootstrap_config: self.bootstrap_config_path().exists(),
        })
    }

    fn write_bootstrap_config(&self, active_data_root: &Path) -> BootstrapConfigResult<()> {
        fs::create_dir_all(&self.default_data_root)?;
        let config = BootstrapConfig {
            active_data_root: PathBuf::from(path_to_display_string(active_data_root)),
            updated_at: Utc::now().to_rfc3339(),
        };
        let json = serde_json::to_string_pretty(&config)?;
        fs::write(self.bootstrap_config_path(), format!("{json}\n"))?;
        Ok(())
    }
}

pub fn default_data_root() -> BootstrapConfigResult<PathBuf> {
    let data_dir = dirs_next::data_dir().ok_or(BootstrapConfigError::DataDirectoryUnavailable)?;
    Ok(data_dir.join(APP_DIR_NAME))
}

pub fn bootstrap_config_path() -> BootstrapConfigResult<PathBuf> {
    Ok(default_data_root()?.join(BOOTSTRAP_CONFIG_FILE_NAME))
}

pub fn get_active_data_root() -> BootstrapConfigResult<PathBuf> {
    BootstrapConfigStore::new(default_data_root()?).active_data_root()
}

pub fn validate_data_root_path(
    new_path: impl AsRef<Path>,
) -> BootstrapConfigResult<DataRootValidationResult> {
    BootstrapConfigStore::new(default_data_root()?).validate_data_root_path(new_path)
}

pub fn set_data_root(input: SetDataRootInput) -> BootstrapConfigResult<DataRootSwitchResult> {
    BootstrapConfigStore::new(default_data_root()?).set_data_root(input)
}

pub fn list_data_root_status() -> BootstrapConfigResult<DataRootStatus> {
    BootstrapConfigStore::new(default_data_root()?).data_root_status()
}

fn invalid_result(path: impl Into<String>, message: impl Into<String>) -> DataRootValidationResult {
    DataRootValidationResult {
        valid: false,
        message: message.into(),
        path: path.into(),
        exists: false,
        has_existing_data: false,
        is_current: false,
    }
}

fn is_root_path(path: &Path) -> bool {
    path.parent().is_none()
}

fn has_existing_yunyin_data(path: &Path) -> bool {
    path.join(DB_FILE_NAME).exists()
        || path.join("projects").exists()
        || path.join(BOOTSTRAP_CONFIG_FILE_NAME).exists()
}

fn comparable_path(path: &Path) -> std::io::Result<PathBuf> {
    if path.exists() {
        return path.canonicalize();
    }

    let mut missing_parts: Vec<OsString> = Vec::new();
    let mut cursor = path;
    while !cursor.exists() {
        let name = cursor
            .file_name()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "路径父级不存在"))?;
        missing_parts.push(name.to_os_string());
        cursor = cursor
            .parent()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "路径父级不存在"))?;
    }

    let mut normalized = cursor.canonicalize()?;
    for part in missing_parts.iter().rev() {
        normalized.push(part);
    }
    Ok(normalized)
}

fn path_to_display_string(path: &Path) -> String {
    let text = path.to_string_lossy().to_string();
    if let Some(stripped) = text.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{stripped}");
    }
    if let Some(stripped) = text.strip_prefix(r"\\?\") {
        return stripped.to_string();
    }
    text
}

fn ensure_path_is_writable_directory_or_parent(path: &Path) -> std::io::Result<()> {
    let writable_dir = if path.exists() {
        if path.is_dir() {
            path.to_path_buf()
        } else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "目标路径不是目录",
            ));
        }
    } else {
        nearest_existing_parent(path)?
    };

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let test_file = writable_dir.join(format!(".yunyin-write-test-{unique}.tmp"));
    fs::write(&test_file, b"test")?;
    fs::remove_file(test_file)?;
    Ok(())
}

fn nearest_existing_parent(path: &Path) -> std::io::Result<PathBuf> {
    let mut cursor = path
        .parent()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "路径父级不存在"))?;
    while !cursor.exists() {
        cursor = cursor
            .parent()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "路径父级不存在"))?;
    }
    if cursor.is_dir() {
        Ok(cursor.to_path_buf())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "路径父级不是目录",
        ))
    }
}

fn copy_dir_recursive(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_dir_recursive(&source_path, &destination_path)?;
        } else {
            fs::copy(&source_path, &destination_path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn set_data_root_copies_sqlite_and_projects_then_writes_bootstrap() {
        let default_dir = tempfile::tempdir().expect("default dir");
        let current_root = default_dir.path().join(APP_DIR_NAME);
        fs::create_dir_all(current_root.join("projects").join("project-a")).expect("projects");
        fs::write(current_root.join(DB_FILE_NAME), "sqlite-bytes").expect("sqlite");
        fs::write(
            current_root
                .join("projects")
                .join("project-a")
                .join("project.json"),
            "{}",
        )
        .expect("project json");

        let target_root = tempfile::tempdir()
            .expect("target parent")
            .path()
            .join("新的 数据目录");
        let store = BootstrapConfigStore::new(&current_root);

        let result = store
            .set_data_root(SetDataRootInput {
                new_path: target_root.to_string_lossy().to_string(),
                migrate_existing: true,
                allow_existing_data: false,
            })
            .expect("switch data root");

        assert!(result.migrated);
        assert!(!result.used_existing_data);
        assert_eq!(PathBuf::from(result.active_data_root), target_root);
        assert_eq!(
            fs::read_to_string(target_root.join(DB_FILE_NAME)).expect("copied sqlite"),
            "sqlite-bytes",
        );
        assert!(target_root
            .join("projects")
            .join("project-a")
            .join("project.json")
            .exists());

        let bootstrap = fs::read_to_string(store.bootstrap_config_path()).expect("bootstrap");
        let config: BootstrapConfig = serde_json::from_str(&bootstrap).expect("parse bootstrap");
        assert_eq!(config.active_data_root, target_root);
    }

    #[test]
    fn existing_data_requires_confirmation_and_switches_without_overwriting() {
        let default_dir = tempfile::tempdir().expect("default dir");
        let current_root = default_dir.path().join(APP_DIR_NAME);
        fs::create_dir_all(current_root.join("projects")).expect("current projects");
        fs::write(current_root.join(DB_FILE_NAME), "current-db").expect("current db");

        let target_root = default_dir.path().join("existing-root");
        fs::create_dir_all(target_root.join("projects")).expect("target projects");
        fs::write(target_root.join(DB_FILE_NAME), "target-db").expect("target db");
        let store = BootstrapConfigStore::new(&current_root);

        let error = store
            .set_data_root(SetDataRootInput {
                new_path: target_root.to_string_lossy().to_string(),
                migrate_existing: true,
                allow_existing_data: false,
            })
            .expect_err("existing data needs confirmation");
        assert!(
            error.to_string().contains("目标目录已有数据")
                || error.to_string().contains("鐩爣鐩綍宸叉湁鏁版嵁")
        );
        assert!(!store.bootstrap_config_path().exists());
        assert_eq!(
            fs::read_to_string(target_root.join(DB_FILE_NAME)).expect("target db unchanged"),
            "target-db",
        );

        let result = store
            .set_data_root(SetDataRootInput {
                new_path: target_root.to_string_lossy().to_string(),
                migrate_existing: true,
                allow_existing_data: true,
            })
            .expect("switch to existing root");

        assert!(!result.migrated);
        assert!(result.used_existing_data);
        assert_eq!(
            fs::read_to_string(target_root.join(DB_FILE_NAME)).expect("target db still unchanged"),
            "target-db",
        );
        assert_eq!(store.active_data_root().expect("active root"), target_root);
    }

    #[test]
    fn validate_rejects_current_root_and_projects_children() {
        let default_dir = tempfile::tempdir().expect("default dir");
        let current_root = default_dir.path().join(APP_DIR_NAME);
        fs::create_dir_all(current_root.join("projects")).expect("current projects");
        let store = BootstrapConfigStore::new(&current_root);

        let current_validation = store
            .validate_data_root_path(&current_root)
            .expect("validate current");
        assert!(!current_validation.valid);
        assert!(current_validation.is_current);

        let project_child = current_root.join("projects").join("project-a");
        let child_validation = store
            .validate_data_root_path(project_child)
            .expect("validate project child");
        assert!(!child_validation.valid);
        assert!(child_validation.message.contains("projects"));
    }
}
