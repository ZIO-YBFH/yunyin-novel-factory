use crate::project_store::{ProjectStore, StoreError};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ChapterWorkflowError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("项目路径安全校验失败: {0}")]
    UnsafeProjectPath(String),
    #[error("项目错误: {0}")]
    ProjectStore(#[from] StoreError),
    #[error("文件系统错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type ChapterWorkflowResult<T> = Result<T, ChapterWorkflowError>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChapterWorkflowStage {
    NotStarted,
    Draft,
    Reviewed,
    Canon,
    MemoryUpdated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChapterWorkflowStatus {
    pub chapter_number: i64,
    pub title: String,
    pub workflow_stage: ChapterWorkflowStage,
    pub draft_exists: bool,
    pub draft_meta_exists: bool,
    pub review_exists: bool,
    pub canon_exists: bool,
    pub canon_meta_exists: bool,
    pub memory_updated: bool,
    pub draft_file: Option<String>,
    pub draft_meta_file: Option<String>,
    pub review_file: Option<String>,
    pub canon_file: Option<String>,
    pub canon_meta_file: Option<String>,
    pub word_count: usize,
    pub updated_at: Option<String>,
    pub next_recommended_action: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChapterWorkflowOverview {
    pub project_id: String,
    pub current_chapter: u32,
    pub chapters: Vec<ChapterWorkflowStatus>,
    pub warnings: Vec<String>,
}

pub struct ChapterWorkflowStore {
    data_root: PathBuf,
}

impl ChapterWorkflowStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn get_chapter_workflow_status(
        &self,
        project_id: &str,
    ) -> ChapterWorkflowResult<ChapterWorkflowOverview> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterWorkflowError::ProjectRequired);
        }

        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        ensure_project_root_under_data_root(&self.data_root, &project.root_path)?;

        let drafts_dir = project.root_path.join("drafts");
        let chapters_dir = project.root_path.join("chapters");
        let memory_dir = project.root_path.join("memory");
        let mut warnings = Vec::new();
        let mut chapter_numbers = BTreeSet::new();

        collect_chapter_numbers_from_dir(
            &drafts_dir,
            "drafts/",
            &mut chapter_numbers,
            &mut warnings,
        );
        collect_chapter_numbers_from_dir(
            &chapters_dir,
            "chapters/",
            &mut chapter_numbers,
            &mut warnings,
        );

        let memory_chapters = read_memory_timeline_chapters(&memory_dir, &mut warnings);
        check_global_summary_file(&memory_dir, &mut warnings);
        chapter_numbers.extend(memory_chapters.iter().copied());

        if project.current_chapter > 0 {
            chapter_numbers.insert(project.current_chapter as i64);
            chapter_numbers.insert(project.current_chapter as i64 + 1);
        } else {
            chapter_numbers.insert(1);
        }

        let chapters = chapter_numbers
            .into_iter()
            .filter(|chapter_number| *chapter_number > 0)
            .map(|chapter_number| {
                build_chapter_status(chapter_number, &drafts_dir, &chapters_dir, &memory_chapters)
            })
            .collect::<Vec<_>>();

        Ok(ChapterWorkflowOverview {
            project_id: project.id,
            current_chapter: project.current_chapter,
            chapters,
            warnings,
        })
    }
}

#[tauri::command]
pub fn get_chapter_workflow_status(project_id: String) -> Result<ChapterWorkflowOverview, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    ChapterWorkflowStore::new(data_root)
        .get_chapter_workflow_status(&project_id)
        .map_err(|error| error.to_string())
}

fn build_chapter_status(
    chapter_number: i64,
    drafts_dir: &Path,
    chapters_dir: &Path,
    memory_chapters: &BTreeSet<i64>,
) -> ChapterWorkflowStatus {
    let stem = chapter_file_stem(chapter_number);
    let draft_path = drafts_dir.join(format!("{stem}.md"));
    let draft_meta_path = drafts_dir.join(format!("{stem}.json"));
    let review_path = drafts_dir.join(format!("{stem}.review.json"));
    let canon_path = chapters_dir.join(format!("{stem}.md"));
    let canon_meta_path = chapters_dir.join(format!("{stem}.json"));

    let draft_exists = draft_path.exists();
    let draft_meta_exists = draft_meta_path.exists();
    let review_exists = review_path.exists();
    let canon_exists = canon_path.exists();
    let canon_meta_exists = canon_meta_path.exists();
    let memory_updated = memory_chapters.contains(&chapter_number);

    let mut warnings = Vec::new();
    if draft_exists && !draft_meta_exists {
        warnings.push("草稿 Markdown 存在但草稿 JSON 缺失。".to_string());
    }
    if draft_meta_exists && !draft_exists {
        warnings.push("草稿 JSON 存在但草稿 Markdown 缺失。".to_string());
    }
    if canon_exists && !canon_meta_exists {
        warnings.push("正史 Markdown 存在但正史 JSON 缺失。".to_string());
    }
    if canon_meta_exists && !canon_exists {
        warnings.push("正史 JSON 存在但正史 Markdown 缺失。".to_string());
    }

    let canon_json = read_json_value(&canon_meta_path);
    let draft_json = read_json_value(&draft_meta_path);
    let review_json = read_json_value(&review_path);

    if canon_meta_exists && canon_json.is_none() {
        warnings.push("正史 JSON 格式异常。".to_string());
    }
    if draft_meta_exists && draft_json.is_none() {
        warnings.push("草稿 JSON 格式异常。".to_string());
    }
    if review_exists && review_json.is_none() {
        warnings.push("质检报告 JSON 格式异常。".to_string());
    }

    let title = title_from_json(canon_json.as_ref())
        .or_else(|| title_from_json(draft_json.as_ref()))
        .or_else(|| markdown_first_heading(&canon_path))
        .or_else(|| markdown_first_heading(&draft_path))
        .unwrap_or_else(|| format!("第 {chapter_number} 章"));

    let word_count = if canon_exists {
        count_text_words(&fs::read_to_string(&canon_path).unwrap_or_default())
    } else if draft_exists {
        count_text_words(&fs::read_to_string(&draft_path).unwrap_or_default())
    } else {
        0
    };

    let updated_at = string_field(canon_json.as_ref(), "updatedAt")
        .or_else(|| string_field(draft_json.as_ref(), "updatedAt"))
        .or_else(|| string_field(review_json.as_ref(), "reviewedAt"))
        .or_else(|| {
            latest_modified_time(&[
                &canon_meta_path,
                &draft_meta_path,
                &review_path,
                &canon_path,
                &draft_path,
            ])
        });

    let workflow_stage = if memory_updated {
        ChapterWorkflowStage::MemoryUpdated
    } else if canon_exists && canon_meta_exists {
        ChapterWorkflowStage::Canon
    } else if review_exists {
        ChapterWorkflowStage::Reviewed
    } else if draft_exists || draft_meta_exists {
        ChapterWorkflowStage::Draft
    } else {
        ChapterWorkflowStage::NotStarted
    };

    ChapterWorkflowStatus {
        chapter_number,
        title,
        workflow_stage,
        draft_exists,
        draft_meta_exists,
        review_exists,
        canon_exists,
        canon_meta_exists,
        memory_updated,
        draft_file: existing_relative_file(draft_exists, "drafts", &stem, "md"),
        draft_meta_file: existing_relative_file(draft_meta_exists, "drafts", &stem, "json"),
        review_file: if review_exists {
            Some(format!("drafts/{stem}.review.json"))
        } else {
            None
        },
        canon_file: existing_relative_file(canon_exists, "chapters", &stem, "md"),
        canon_meta_file: existing_relative_file(canon_meta_exists, "chapters", &stem, "json"),
        word_count,
        updated_at,
        next_recommended_action: next_recommended_action(workflow_stage),
        warnings,
    }
}

fn collect_chapter_numbers_from_dir(
    dir: &Path,
    label: &str,
    chapter_numbers: &mut BTreeSet<i64>,
    warnings: &mut Vec<String>,
) {
    if !dir.exists() {
        warnings.push(format!("{label} 不存在。"));
        return;
    }
    if !dir.is_dir() {
        warnings.push(format!("{label} 不是目录。"));
        return;
    }

    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            warnings.push(format!("读取 {label} 失败：{error}"));
            return;
        }
    };

    for entry in entries.flatten() {
        if let Some(file_name) = entry.file_name().to_str() {
            if let Some(chapter_number) = chapter_number_from_file_name(file_name) {
                chapter_numbers.insert(chapter_number);
            }
        }
    }
}

fn read_memory_timeline_chapters(memory_dir: &Path, warnings: &mut Vec<String>) -> BTreeSet<i64> {
    let mut chapter_numbers = BTreeSet::new();
    if !memory_dir.exists() {
        warnings.push("memory/ 不存在。".to_string());
        return chapter_numbers;
    }
    if !memory_dir.is_dir() {
        warnings.push("memory/ 不是目录。".to_string());
        return chapter_numbers;
    }

    let timeline_path = memory_dir.join("timeline.json");
    if !timeline_path.exists() {
        return chapter_numbers;
    }

    let content = match fs::read_to_string(&timeline_path) {
        Ok(content) => content,
        Err(error) => {
            warnings.push(format!("读取 memory/timeline.json 失败：{error}"));
            return chapter_numbers;
        }
    };
    let value = match serde_json::from_str::<Value>(&content) {
        Ok(value) => value,
        Err(_) => {
            warnings.push("memory/timeline.json 格式异常。".to_string());
            return chapter_numbers;
        }
    };

    if let Some(items) = value.as_array() {
        for item in items {
            if let Some(chapter_number) = item
                .get("chapterNumber")
                .or_else(|| item.get("chapter_number"))
                .and_then(Value::as_i64)
                .filter(|number| *number > 0)
            {
                chapter_numbers.insert(chapter_number);
            }
        }
    } else {
        warnings.push("memory/timeline.json 格式异常：根节点不是数组。".to_string());
    }

    chapter_numbers
}

fn check_global_summary_file(memory_dir: &Path, warnings: &mut Vec<String>) {
    if memory_dir.exists() && memory_dir.is_dir() && !memory_dir.join("global-summary.md").exists()
    {
        warnings.push("memory/global-summary.md 不存在。".to_string());
    }
}

fn chapter_number_from_file_name(file_name: &str) -> Option<i64> {
    let stem = file_name
        .strip_suffix(".review.json")
        .or_else(|| file_name.strip_suffix(".json"))
        .or_else(|| file_name.strip_suffix(".md"))?;
    let digits = stem.strip_prefix("chapter-")?;
    if digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok().filter(|number| *number > 0)
}

fn chapter_file_stem(chapter_number: i64) -> String {
    format!("chapter-{chapter_number:04}")
}

fn existing_relative_file(
    exists: bool,
    directory: &str,
    stem: &str,
    extension: &str,
) -> Option<String> {
    exists.then(|| format!("{directory}/{stem}.{extension}"))
}

fn read_json_value(path: &Path) -> Option<Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str::<Value>(&content).ok())
}

fn title_from_json(value: Option<&Value>) -> Option<String> {
    string_field(value, "title").filter(|title| !title.trim().is_empty())
}

fn string_field(value: Option<&Value>, key: &str) -> Option<String> {
    value?
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn markdown_first_heading(path: &Path) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    content
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|line| !line.is_empty())
}

fn count_text_words(content: &str) -> usize {
    content
        .chars()
        .filter(|character| !character.is_whitespace())
        .count()
}

fn latest_modified_time(paths: &[&Path]) -> Option<String> {
    paths
        .iter()
        .filter_map(|path| {
            path.metadata()
                .ok()
                .and_then(|metadata| metadata.modified().ok())
        })
        .max()
        .map(system_time_to_rfc3339)
}

fn system_time_to_rfc3339(time: SystemTime) -> String {
    let datetime: DateTime<Utc> = time.into();
    datetime.to_rfc3339()
}

fn next_recommended_action(stage: ChapterWorkflowStage) -> String {
    match stage {
        ChapterWorkflowStage::NotStarted => "建议去单章创作。",
        ChapterWorkflowStage::Draft => "建议去章节质检。",
        ChapterWorkflowStage::Reviewed => "建议去正史入库。",
        ChapterWorkflowStage::Canon => "建议去记忆账本。",
        ChapterWorkflowStage::MemoryUpdated => "本章流程已完成，可继续下一章。",
    }
    .to_string()
}

fn ensure_project_root_under_data_root(
    data_root: &Path,
    project_root: &Path,
) -> ChapterWorkflowResult<()> {
    if project_root.as_os_str().is_empty() || !project_root.is_absolute() {
        return Err(ChapterWorkflowError::UnsafeProjectPath(
            "项目路径为空或不是绝对路径".to_string(),
        ));
    }

    let canonical_projects_root = data_root.join("projects").canonicalize()?;
    let canonical_project_root = project_root.canonicalize()?;
    if canonical_project_root.parent() != Some(canonical_projects_root.as_path()) {
        return Err(ChapterWorkflowError::UnsafeProjectPath(
            "项目目录不在当前 activeDataRoot/projects/ 下".to_string(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_store::{CreateProjectInput, ProjectStore, UpdateProjectInput};
    use std::fs;
    use std::path::Path;

    fn create_project(temp_dir: &Path) -> crate::project_store::Project {
        ProjectStore::new(temp_dir)
            .expect("project store")
            .create_project(CreateProjectInput {
                name: "章节管理测试".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试章节工作流状态。".to_string(),
            })
            .expect("create project")
    }

    fn write_chapter_one_complete(project_root: &Path) {
        let drafts_dir = project_root.join("drafts");
        let chapters_dir = project_root.join("chapters");
        let memory_dir = project_root.join("memory");
        fs::write(
            drafts_dir.join("chapter-0001.md"),
            "# 草稿标题\n\n草稿正文。",
        )
        .expect("write draft md");
        fs::write(
            drafts_dir.join("chapter-0001.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "草稿标题",
                "targetWords": 2000,
                "userRequirement": "",
                "generationMode": "standard",
                "status": "draft",
                "contentFile": "chapter-0001.md",
                "createdAt": "2026-05-27T00:00:00Z",
                "updatedAt": "2026-05-27T01:00:00Z"
            })
            .to_string(),
        )
        .expect("write draft json");
        fs::write(
            drafts_dir.join("chapter-0001.review.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "草稿标题",
                "status": "review",
                "reviewedAt": "2026-05-27T02:00:00Z"
            })
            .to_string(),
        )
        .expect("write review json");
        fs::write(chapters_dir.join("chapter-0001.md"), "正式正文。").expect("write canon md");
        fs::write(
            chapters_dir.join("chapter-0001.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "正史标题",
                "status": "canon",
                "contentFile": "chapter-0001.md",
                "wordCount": 5,
                "updatedAt": "2026-05-27T03:00:00Z"
            })
            .to_string(),
        )
        .expect("write canon json");
        fs::write(
            memory_dir.join("timeline.json"),
            serde_json::json!([
                {
                    "chapterNumber": 1,
                    "event": "第一章已进入记忆"
                }
            ])
            .to_string(),
        )
        .expect("write timeline");
    }

    #[test]
    fn workflow_status_reads_chapter_files_and_recommends_next_step() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project = create_project(temp_dir.path());
        ProjectStore::new(temp_dir.path())
            .expect("project store")
            .update_project(
                &project.id,
                UpdateProjectInput {
                    name: project.name.clone(),
                    genre: project.genre.clone(),
                    summary: project.summary.clone(),
                    current_chapter: 1,
                },
            )
            .expect("update current chapter");
        write_chapter_one_complete(&project.root_path);

        let overview = ChapterWorkflowStore::new(temp_dir.path())
            .get_chapter_workflow_status(&project.id)
            .expect("workflow status");

        assert_eq!(overview.project_id, project.id);
        assert_eq!(overview.current_chapter, 1);
        let chapter_one = overview
            .chapters
            .iter()
            .find(|item| item.chapter_number == 1)
            .expect("chapter one status");
        assert_eq!(chapter_one.title, "正史标题");
        assert_eq!(
            chapter_one.workflow_stage,
            ChapterWorkflowStage::MemoryUpdated
        );
        assert!(chapter_one.draft_exists);
        assert!(chapter_one.draft_meta_exists);
        assert!(chapter_one.review_exists);
        assert!(chapter_one.canon_exists);
        assert!(chapter_one.canon_meta_exists);
        assert!(chapter_one.memory_updated);
        assert_eq!(
            chapter_one.draft_file.as_deref(),
            Some("drafts/chapter-0001.md")
        );
        assert_eq!(
            chapter_one.canon_file.as_deref(),
            Some("chapters/chapter-0001.md")
        );
        assert_eq!(chapter_one.word_count, 5);
        assert_eq!(
            chapter_one.updated_at.as_deref(),
            Some("2026-05-27T03:00:00Z")
        );
        assert_eq!(
            chapter_one.next_recommended_action,
            "本章流程已完成，可继续下一章。"
        );
        assert!(chapter_one.warnings.is_empty());

        let chapter_two = overview
            .chapters
            .iter()
            .find(|item| item.chapter_number == 2)
            .expect("current chapter plus one");
        assert_eq!(chapter_two.workflow_stage, ChapterWorkflowStage::NotStarted);
        assert_eq!(chapter_two.next_recommended_action, "建议去单章创作。");
    }

    #[test]
    fn workflow_status_reports_missing_metadata_and_invalid_timeline() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project = create_project(temp_dir.path());
        fs::write(
            project.root_path.join("drafts").join("chapter-0001.md"),
            "# 第一章\n\n只有草稿正文。",
        )
        .expect("write draft without metadata");
        fs::write(
            project.root_path.join("chapters").join("chapter-0001.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "孤立正史元信息",
                "updatedAt": "2026-05-27T03:00:00Z"
            })
            .to_string(),
        )
        .expect("write canon metadata without markdown");
        fs::write(
            project.root_path.join("memory").join("timeline.json"),
            "{ this is not valid json",
        )
        .expect("write invalid timeline");

        let overview = ChapterWorkflowStore::new(temp_dir.path())
            .get_chapter_workflow_status(&project.id)
            .expect("workflow status still returns warnings");
        assert!(overview
            .warnings
            .iter()
            .any(|warning| warning.contains("memory/timeline.json 格式异常")));

        let chapter_one = overview
            .chapters
            .iter()
            .find(|item| item.chapter_number == 1)
            .expect("chapter one status");
        assert_eq!(chapter_one.workflow_stage, ChapterWorkflowStage::Draft);
        assert!(chapter_one
            .warnings
            .iter()
            .any(|warning| warning.contains("草稿 Markdown 存在但草稿 JSON 缺失")));
        assert!(chapter_one
            .warnings
            .iter()
            .any(|warning| warning.contains("正史 JSON 存在但正史 Markdown 缺失")));
        assert!(!chapter_one.memory_updated);
    }
}
