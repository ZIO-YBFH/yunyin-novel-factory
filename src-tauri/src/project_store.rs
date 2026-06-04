use crate::bootstrap_config;
use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;
use uuid::Uuid;

const DB_FILE_NAME: &str = "app.sqlite";

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("本地数据目录不可用")]
    DataDirectoryUnavailable,
    #[error("项目名称不能为空")]
    EmptyProjectName,
    #[error("项目不存在: {0}")]
    ProjectNotFound(String),
    #[error("项目路径安全校验失败: {0}")]
    UnsafeProjectPath(String),
    #[error("文件系统错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite 错误: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
    #[error("启动配置错误: {0}")]
    BootstrapConfig(String),
}

pub type StoreResult<T> = Result<T, StoreError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub genre: String,
    pub summary: String,
    pub current_chapter: u32,
    pub root_path: PathBuf,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub genre: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub name: String,
    pub genre: String,
    pub summary: String,
    pub current_chapter: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeleteProjectResult {
    pub project_id: String,
    pub directory_removed: bool,
    pub message: String,
}

pub struct ProjectStore {
    data_root: PathBuf,
}

impl ProjectStore {
    pub fn default_data_root() -> StoreResult<PathBuf> {
        bootstrap_config::default_data_root().map_err(|_| StoreError::DataDirectoryUnavailable)
    }

    pub fn active_data_root() -> StoreResult<PathBuf> {
        bootstrap_config::get_active_data_root()
            .map_err(|error| StoreError::BootstrapConfig(error.to_string()))
    }

    pub fn new(data_root: impl AsRef<Path>) -> StoreResult<Self> {
        let data_root = data_root.as_ref().to_path_buf();
        fs::create_dir_all(data_root.join("projects"))?;

        let store = Self { data_root };
        store.init_schema()?;
        Ok(store)
    }

    pub fn from_default_data_root() -> StoreResult<Self> {
        Self::new(Self::default_data_root()?)
    }

    pub fn from_active_data_root() -> StoreResult<Self> {
        Self::new(Self::active_data_root()?)
    }

    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    pub fn list_projects(&self) -> StoreResult<Vec<Project>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, name, genre, summary, current_chapter, root_path, created_at, updated_at
             FROM projects
             ORDER BY updated_at DESC",
        )?;

        let projects = statement
            .query_map([], |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    genre: row.get(2)?,
                    summary: row.get(3)?,
                    current_chapter: row.get(4)?,
                    root_path: PathBuf::from(row.get::<_, String>(5)?),
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(projects)
    }

    pub fn create_project(&self, input: CreateProjectInput) -> StoreResult<Project> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(StoreError::EmptyProjectName);
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let root_path = self.data_root.join("projects").join(&id);

        let project = Project {
            id,
            name,
            genre: input.genre.trim().to_string(),
            summary: input.summary.trim().to_string(),
            current_chapter: 0,
            root_path,
            created_at: now.clone(),
            updated_at: now,
        };

        self.create_project_files(&project)?;
        self.insert_project_index(&project)?;

        Ok(project)
    }

    pub fn open_project(&self, project_id: &str) -> StoreResult<Project> {
        let root_path = self.project_root_from_index(project_id)?;
        let project_json = fs::read_to_string(root_path.join("project.json"))?;
        Ok(serde_json::from_str(&project_json)?)
    }

    pub fn update_project(
        &self,
        project_id: &str,
        input: UpdateProjectInput,
    ) -> StoreResult<Project> {
        let mut project = self.open_project(project_id)?;
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(StoreError::EmptyProjectName);
        }

        project.name = name;
        project.genre = input.genre.trim().to_string();
        project.summary = input.summary.trim().to_string();
        project.current_chapter = input.current_chapter;
        project.updated_at = Utc::now().to_rfc3339();

        self.write_project_json(&project)?;
        self.update_project_index(&project)?;

        Ok(project)
    }

    pub fn delete_project(&self, project_id: &str) -> StoreResult<DeleteProjectResult> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(StoreError::ProjectNotFound(project_id.to_string()));
        }

        let root_path = self.project_root_from_index(project_id)?;
        self.ensure_safe_project_root(&root_path)?;

        let directory_removed = if root_path.exists() {
            fs::remove_dir_all(&root_path)?;
            true
        } else {
            false
        };

        self.delete_project_index(project_id)?;

        Ok(DeleteProjectResult {
            project_id: project_id.to_string(),
            directory_removed,
            message: if directory_removed {
                "项目已删除。".to_string()
            } else {
                "项目目录已不存在，已清理项目索引。".to_string()
            },
        })
    }

    fn init_schema(&self) -> StoreResult<()> {
        let connection = self.connection()?;
        connection.execute(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                genre TEXT NOT NULL,
                summary TEXT NOT NULL,
                current_chapter INTEGER NOT NULL,
                root_path TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;
        Ok(())
    }

    fn connection(&self) -> StoreResult<Connection> {
        Ok(Connection::open(self.data_root.join(DB_FILE_NAME))?)
    }

    fn create_project_files(&self, project: &Project) -> StoreResult<()> {
        fs::create_dir_all(project.root_path.join("chapters"))?;
        fs::create_dir_all(project.root_path.join("drafts"))?;
        fs::create_dir_all(project.root_path.join("memory"))?;
        fs::create_dir_all(project.root_path.join("outline"))?;
        fs::create_dir_all(project.root_path.join("exports"))?;
        fs::create_dir_all(project.root_path.join("logs"))?;

        self.write_project_json(project)?;
        write_json(
            project.root_path.join("settings.json"),
            &serde_json::json!({ "schemaVersion": 1 }),
        )?;
        write_text(project.root_path.join("novel-bible.md"), "# 项目圣经\n\n")?;

        write_json(
            project.root_path.join("memory").join("characters.json"),
            &serde_json::json!([]),
        )?;
        write_json(
            project.root_path.join("memory").join("timeline.json"),
            &serde_json::json!([]),
        )?;
        write_json(
            project.root_path.join("memory").join("foreshadows.json"),
            &serde_json::json!([]),
        )?;
        write_json(
            project.root_path.join("memory").join("sweet-points.json"),
            &serde_json::json!([]),
        )?;
        write_json(
            project.root_path.join("memory").join("risks.json"),
            &serde_json::json!([]),
        )?;
        write_text(
            project.root_path.join("memory").join("global-summary.md"),
            "# 全局摘要\n\n",
        )?;
        write_json(
            project.root_path.join("memory").join("style-profile.json"),
            &serde_json::json!({}),
        )?;

        write_text(
            project.root_path.join("outline").join("whole-outline.md"),
            "# 全书粗纲\n\n",
        )?;
        write_text(
            project.root_path.join("outline").join("volume-outline.md"),
            "# 分卷结构\n\n",
        )?;
        write_json(
            project
                .root_path
                .join("outline")
                .join("rolling-outline.json"),
            &serde_json::json!([]),
        )?;

        Ok(())
    }

    fn write_project_json(&self, project: &Project) -> StoreResult<()> {
        write_json(project.root_path.join("project.json"), project)
    }

    fn insert_project_index(&self, project: &Project) -> StoreResult<()> {
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO projects (
                id, name, genre, summary, current_chapter, root_path, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                project.id,
                project.name,
                project.genre,
                project.summary,
                project.current_chapter,
                project.root_path.to_string_lossy(),
                project.created_at,
                project.updated_at
            ],
        )?;
        Ok(())
    }

    fn update_project_index(&self, project: &Project) -> StoreResult<()> {
        let connection = self.connection()?;
        connection.execute(
            "UPDATE projects
             SET name = ?2,
                 genre = ?3,
                 summary = ?4,
                 current_chapter = ?5,
                 root_path = ?6,
                 updated_at = ?7
             WHERE id = ?1",
            params![
                project.id,
                project.name,
                project.genre,
                project.summary,
                project.current_chapter,
                project.root_path.to_string_lossy(),
                project.updated_at
            ],
        )?;
        Ok(())
    }

    fn delete_project_index(&self, project_id: &str) -> StoreResult<()> {
        let connection = self.connection()?;
        connection.execute("DELETE FROM projects WHERE id = ?1", params![project_id])?;
        Ok(())
    }

    fn project_root_from_index(&self, project_id: &str) -> StoreResult<PathBuf> {
        let connection = self.connection()?;
        let root_path = connection.query_row(
            "SELECT root_path FROM projects WHERE id = ?1",
            params![project_id],
            |row| row.get::<_, String>(0),
        );

        match root_path {
            Ok(path) => Ok(PathBuf::from(path)),
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                Err(StoreError::ProjectNotFound(project_id.to_string()))
            }
            Err(error) => Err(StoreError::Sqlite(error)),
        }
    }

    fn ensure_safe_project_root(&self, root_path: &Path) -> StoreResult<()> {
        if root_path.as_os_str().is_empty() {
            return Err(StoreError::UnsafeProjectPath("项目路径为空".to_string()));
        }
        if !root_path.is_absolute() {
            return Err(StoreError::UnsafeProjectPath(
                "项目路径不是绝对路径".to_string(),
            ));
        }

        let projects_root = self.data_root.join("projects");
        let canonical_projects_root = projects_root.canonicalize()?;
        let canonical_data_root = self.data_root.canonicalize()?;

        if root_path == canonical_data_root || root_path == canonical_projects_root {
            return Err(StoreError::UnsafeProjectPath(
                "拒绝删除应用数据根目录或 projects 根目录".to_string(),
            ));
        }

        if root_path.exists() {
            let metadata = fs::metadata(root_path)?;
            if !metadata.is_dir() {
                return Err(StoreError::UnsafeProjectPath(
                    "项目路径不是目录".to_string(),
                ));
            }

            let canonical_root = root_path.canonicalize()?;
            if canonical_root == canonical_data_root || canonical_root == canonical_projects_root {
                return Err(StoreError::UnsafeProjectPath(
                    "拒绝删除应用数据根目录或 projects 根目录".to_string(),
                ));
            }
            if canonical_root.parent() != Some(canonical_projects_root.as_path()) {
                return Err(StoreError::UnsafeProjectPath(
                    "项目目录不在应用 projects 目录下".to_string(),
                ));
            }
        } else {
            if root_path.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir | std::path::Component::CurDir
                )
            }) {
                return Err(StoreError::UnsafeProjectPath(
                    "项目路径包含相对路径片段".to_string(),
                ));
            }
            if root_path.parent() != Some(projects_root.as_path()) {
                return Err(StoreError::UnsafeProjectPath(
                    "项目目录不在应用 projects 目录下".to_string(),
                ));
            }
        }

        Ok(())
    }
}

fn write_json(path: impl AsRef<Path>, value: &impl Serialize) -> StoreResult<()> {
    let json = serde_json::to_string_pretty(value)?;
    fs::write(path, format!("{json}\n"))?;
    Ok(())
}

fn write_text(path: impl AsRef<Path>, content: &str) -> StoreResult<()> {
    fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_project_persists_index_and_project_files() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let store = ProjectStore::new(temp_dir.path()).expect("create store");

        let project = store
            .create_project(CreateProjectInput {
                name: "第一本书".to_string(),
                genre: "都市爽文".to_string(),
                summary: "小白作者测试项目".to_string(),
            })
            .expect("create project");

        assert_eq!(project.name, "第一本书");
        assert_eq!(project.genre, "都市爽文");
        assert_eq!(project.current_chapter, 0);
        assert!(project.root_path.exists());
        assert!(project.root_path.join("project.json").exists());
        assert!(project.root_path.join("settings.json").exists());
        assert!(project.root_path.join("novel-bible.md").exists());
        assert!(project.root_path.join("chapters").is_dir());
        assert!(project.root_path.join("drafts").is_dir());
        assert!(project
            .root_path
            .join("memory")
            .join("characters.json")
            .exists());
        assert!(project
            .root_path
            .join("outline")
            .join("rolling-outline.json")
            .exists());

        let projects = store.list_projects().expect("list projects");
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].id, project.id);
    }

    #[test]
    fn opening_and_updating_project_uses_local_project_json() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let store = ProjectStore::new(temp_dir.path()).expect("create store");
        let project = store
            .create_project(CreateProjectInput {
                name: "旧书名".to_string(),
                genre: "玄幻".to_string(),
                summary: "旧简介".to_string(),
            })
            .expect("create project");

        let updated = store
            .update_project(
                &project.id,
                UpdateProjectInput {
                    name: "新书名".to_string(),
                    genre: "现言".to_string(),
                    summary: "新简介".to_string(),
                    current_chapter: 3,
                },
            )
            .expect("update project");

        assert_eq!(updated.name, "新书名");
        assert_eq!(updated.genre, "现言");
        assert_eq!(updated.summary, "新简介");
        assert_eq!(updated.current_chapter, 3);

        let reopened = store.open_project(&project.id).expect("open project");
        assert_eq!(reopened.name, "新书名");
        assert_eq!(reopened.current_chapter, 3);
    }

    #[test]
    fn delete_project_removes_directory_and_index() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let store = ProjectStore::new(temp_dir.path()).expect("create store");
        let project = store
            .create_project(CreateProjectInput {
                name: "待删除项目".to_string(),
                genre: "悬疑".to_string(),
                summary: "删除测试".to_string(),
            })
            .expect("create project");
        let project_root = project.root_path.clone();
        assert!(project_root.exists());

        let result = store.delete_project(&project.id).expect("delete project");

        assert!(result.directory_removed);
        assert_eq!(result.message, "项目已删除。");
        assert!(!project_root.exists());
        assert!(store.list_projects().expect("list projects").is_empty());
    }

    #[test]
    fn delete_project_rejects_index_path_outside_projects_directory() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let store = ProjectStore::new(temp_dir.path()).expect("create store");
        let project = store
            .create_project(CreateProjectInput {
                name: "异常路径项目".to_string(),
                genre: "测试".to_string(),
                summary: "路径安全测试".to_string(),
            })
            .expect("create project");
        let outside_dir = temp_dir.path().join("outside-project");
        fs::create_dir_all(&outside_dir).expect("create outside dir");
        fs::write(outside_dir.join("keep.txt"), "must stay").expect("write outside file");
        let connection = store.connection().expect("connection");
        connection
            .execute(
                "UPDATE projects SET root_path = ?2 WHERE id = ?1",
                params![project.id, outside_dir.to_string_lossy()],
            )
            .expect("tamper project path");

        let error = store
            .delete_project(&project.id)
            .expect_err("unsafe path should be rejected");

        assert!(error.to_string().contains("项目路径安全校验失败"));
        assert!(outside_dir.join("keep.txt").exists());
        assert_eq!(store.list_projects().expect("list projects").len(), 1);
    }

    #[test]
    fn delete_project_cleans_index_when_directory_is_missing() {
        let temp_dir = tempfile::tempdir().expect("create temp dir");
        let store = ProjectStore::new(temp_dir.path()).expect("create store");
        let project = store
            .create_project(CreateProjectInput {
                name: "目录丢失项目".to_string(),
                genre: "测试".to_string(),
                summary: "目录丢失测试".to_string(),
            })
            .expect("create project");
        fs::remove_dir_all(&project.root_path).expect("remove project dir first");

        let result = store.delete_project(&project.id).expect("delete project");

        assert!(!result.directory_removed);
        assert_eq!(result.message, "项目目录已不存在，已清理项目索引。");
        assert!(store.list_projects().expect("list projects").is_empty());
    }
}
