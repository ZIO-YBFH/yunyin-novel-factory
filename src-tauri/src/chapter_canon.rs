use crate::project_store::{Project, ProjectStore, StoreError, UpdateProjectInput};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

const CANON_STATUS: &str = "canon";

#[derive(Debug, Error)]
pub enum ChapterCanonError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("章节号必须是正整数。")]
    InvalidChapterNumber,
    #[error("缺少对应章节草稿 Markdown。")]
    DraftMarkdownRequired,
    #[error("缺少对应章节草稿 JSON。")]
    DraftMetadataRequired,
    #[error("该草稿尚未完成章节质检，请先生成并保存质检报告后再入库。")]
    ReviewRequired,
    #[error("目标正史章节已存在，需要确认覆盖。")]
    CanonAlreadyExists,
    #[error("项目路径安全校验失败: {0}")]
    UnsafeProjectPath(String),
    #[error("项目错误: {0}")]
    ProjectStore(#[from] StoreError),
    #[error("文件系统错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type ChapterCanonResult<T> = Result<T, ChapterCanonError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CanonChapter {
    pub chapter_number: i64,
    pub title: String,
    pub status: String,
    pub content_file: String,
    pub source_draft_file: String,
    pub source_draft_meta_file: String,
    pub source_review_file: String,
    pub target_words: i64,
    pub word_count: usize,
    pub content: String,
    pub imported_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CanonImportPreview {
    pub chapter_number: i64,
    pub title: String,
    pub draft_file: String,
    pub draft_meta_file: String,
    pub review_file: String,
    pub canon_content_file: String,
    pub canon_meta_file: String,
    pub draft_markdown_exists: bool,
    pub draft_metadata_exists: bool,
    pub review_exists: bool,
    pub canon_exists: bool,
    pub current_chapter: u32,
    pub next_current_chapter: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCanonChapterInput {
    pub project_id: String,
    pub chapter_number: i64,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChapterDraftMetadata {
    chapter_number: i64,
    title: String,
    target_words: i64,
    user_requirement: String,
    generation_mode: String,
    status: String,
    content_file: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CanonChapterMetadata {
    chapter_number: i64,
    title: String,
    status: String,
    content_file: String,
    source_draft_file: String,
    source_draft_meta_file: String,
    source_review_file: String,
    target_words: i64,
    word_count: usize,
    imported_at: String,
    updated_at: String,
}

#[derive(Debug)]
struct CanonImportSource {
    project: Project,
    chapters_dir: PathBuf,
    draft_content: String,
    draft_metadata: ChapterDraftMetadata,
    draft_file: String,
    draft_meta_file: String,
    review_file: String,
    canon_content_file: String,
    canon_content_path: PathBuf,
    canon_meta_path: PathBuf,
}

pub struct ChapterCanonStore {
    data_root: PathBuf,
}

impl ChapterCanonStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn prepare_canon_import(
        &self,
        project_id: &str,
        chapter_number: i64,
    ) -> ChapterCanonResult<CanonImportPreview> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterCanonError::ProjectRequired);
        }
        let stem = chapter_file_stem(chapter_number)?;
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        ensure_project_root_under_data_root(&self.data_root, &project.root_path)?;

        let drafts_dir = project.root_path.join("drafts");
        let chapters_dir = project.root_path.join("chapters");
        let draft_meta_path = drafts_dir.join(format!("{stem}.json"));
        let title = read_draft_title(&draft_meta_path).unwrap_or_default();

        Ok(CanonImportPreview {
            chapter_number,
            title,
            draft_file: format!("{stem}.md"),
            draft_meta_file: format!("{stem}.json"),
            review_file: format!("{stem}.review.json"),
            canon_content_file: format!("{stem}.md"),
            canon_meta_file: format!("{stem}.json"),
            draft_markdown_exists: drafts_dir.join(format!("{stem}.md")).exists(),
            draft_metadata_exists: draft_meta_path.exists(),
            review_exists: drafts_dir.join(format!("{stem}.review.json")).exists(),
            canon_exists: chapters_dir.join(format!("{stem}.md")).exists()
                || chapters_dir.join(format!("{stem}.json")).exists(),
            current_chapter: project.current_chapter,
            next_current_chapter: project.current_chapter.max(chapter_number as u32),
        })
    }

    pub fn get_canon_chapter(
        &self,
        project_id: &str,
        chapter_number: i64,
    ) -> ChapterCanonResult<Option<CanonChapter>> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterCanonError::ProjectRequired);
        }
        let stem = chapter_file_stem(chapter_number)?;
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        ensure_project_root_under_data_root(&self.data_root, &project.root_path)?;

        let chapters_dir = project.root_path.join("chapters");
        let content_path = chapters_dir.join(format!("{stem}.md"));
        let metadata_path = chapters_dir.join(format!("{stem}.json"));
        if !content_path.exists() && !metadata_path.exists() {
            return Ok(None);
        }

        let metadata: CanonChapterMetadata =
            serde_json::from_str(&fs::read_to_string(metadata_path)?)?;
        let content = fs::read_to_string(content_path)?;
        Ok(Some(CanonChapter::from_metadata(metadata, content)))
    }

    pub fn import_canon_chapter(
        &self,
        input: ImportCanonChapterInput,
    ) -> ChapterCanonResult<CanonChapter> {
        let source = self.load_canon_source(&input.project_id, input.chapter_number)?;
        let canon_exists = source.canon_content_path.exists() || source.canon_meta_path.exists();
        if canon_exists && !input.overwrite {
            return Err(ChapterCanonError::CanonAlreadyExists);
        }

        fs::create_dir_all(&source.chapters_dir)?;
        let now = Utc::now().to_rfc3339();
        let metadata = CanonChapterMetadata {
            chapter_number: source.draft_metadata.chapter_number,
            title: source.draft_metadata.title.clone(),
            status: CANON_STATUS.to_string(),
            content_file: source.canon_content_file.clone(),
            source_draft_file: source.draft_file.clone(),
            source_draft_meta_file: source.draft_meta_file.clone(),
            source_review_file: source.review_file.clone(),
            target_words: source.draft_metadata.target_words,
            word_count: count_words_for_canon(&source.draft_content),
            imported_at: now.clone(),
            updated_at: now,
        };

        fs::write(&source.canon_content_path, &source.draft_content)?;
        fs::write(
            &source.canon_meta_path,
            format!("{}\n", serde_json::to_string_pretty(&metadata)?),
        )?;

        let next_current_chapter = source
            .project
            .current_chapter
            .max(source.draft_metadata.chapter_number as u32);
        if next_current_chapter != source.project.current_chapter {
            ProjectStore::new(&self.data_root)?.update_project(
                &source.project.id,
                UpdateProjectInput {
                    name: source.project.name.clone(),
                    genre: source.project.genre.clone(),
                    summary: source.project.summary.clone(),
                    current_chapter: next_current_chapter,
                },
            )?;
        }

        Ok(CanonChapter::from_metadata(metadata, source.draft_content))
    }

    fn load_canon_source(
        &self,
        project_id: &str,
        chapter_number: i64,
    ) -> ChapterCanonResult<CanonImportSource> {
        let project_id = project_id.trim();
        if project_id.is_empty() {
            return Err(ChapterCanonError::ProjectRequired);
        }
        let stem = chapter_file_stem(chapter_number)?;
        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        ensure_project_root_under_data_root(&self.data_root, &project.root_path)?;

        let drafts_dir = project.root_path.join("drafts");
        let chapters_dir = project.root_path.join("chapters");
        let draft_content_path = drafts_dir.join(format!("{stem}.md"));
        let draft_meta_path = drafts_dir.join(format!("{stem}.json"));
        let review_path = drafts_dir.join(format!("{stem}.review.json"));
        if !draft_content_path.exists() {
            return Err(ChapterCanonError::DraftMarkdownRequired);
        }
        if !draft_meta_path.exists() {
            return Err(ChapterCanonError::DraftMetadataRequired);
        }
        if !review_path.exists() {
            return Err(ChapterCanonError::ReviewRequired);
        }

        let draft_content = fs::read_to_string(&draft_content_path)?;
        let draft_metadata: ChapterDraftMetadata =
            serde_json::from_str(&fs::read_to_string(&draft_meta_path)?)?;

        Ok(CanonImportSource {
            project,
            chapters_dir: chapters_dir.clone(),
            draft_content,
            draft_metadata,
            draft_file: format!("{stem}.md"),
            draft_meta_file: format!("{stem}.json"),
            review_file: format!("{stem}.review.json"),
            canon_content_file: format!("{stem}.md"),
            canon_content_path: chapters_dir.join(format!("{stem}.md")),
            canon_meta_path: chapters_dir.join(format!("{stem}.json")),
        })
    }
}

impl CanonChapter {
    fn from_metadata(metadata: CanonChapterMetadata, content: String) -> Self {
        Self {
            chapter_number: metadata.chapter_number,
            title: metadata.title,
            status: metadata.status,
            content_file: metadata.content_file,
            source_draft_file: metadata.source_draft_file,
            source_draft_meta_file: metadata.source_draft_meta_file,
            source_review_file: metadata.source_review_file,
            target_words: metadata.target_words,
            word_count: metadata.word_count,
            content,
            imported_at: metadata.imported_at,
            updated_at: metadata.updated_at,
        }
    }
}

#[tauri::command]
pub fn prepare_canon_import(
    project_id: String,
    chapter_number: i64,
) -> Result<CanonImportPreview, String> {
    chapter_canon_store()?
        .prepare_canon_import(&project_id, chapter_number)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_canon_chapter(
    project_id: String,
    chapter_number: i64,
) -> Result<Option<CanonChapter>, String> {
    chapter_canon_store()?
        .get_canon_chapter(&project_id, chapter_number)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn import_canon_chapter(input: ImportCanonChapterInput) -> Result<CanonChapter, String> {
    chapter_canon_store()?
        .import_canon_chapter(input)
        .map_err(|error| error.to_string())
}

fn chapter_canon_store() -> Result<ChapterCanonStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(ChapterCanonStore::new(data_root))
}

fn chapter_file_stem(chapter_number: i64) -> ChapterCanonResult<String> {
    if chapter_number <= 0 || chapter_number > u32::MAX as i64 {
        return Err(ChapterCanonError::InvalidChapterNumber);
    }
    Ok(format!("chapter-{chapter_number:04}"))
}

fn ensure_project_root_under_data_root(
    data_root: &Path,
    project_root: &Path,
) -> ChapterCanonResult<()> {
    if project_root.as_os_str().is_empty() || !project_root.is_absolute() {
        return Err(ChapterCanonError::UnsafeProjectPath(
            "项目路径为空或不是绝对路径".to_string(),
        ));
    }

    let canonical_projects_root = data_root.join("projects").canonicalize()?;
    let canonical_project_root = project_root.canonicalize()?;
    if canonical_project_root.parent() != Some(canonical_projects_root.as_path()) {
        return Err(ChapterCanonError::UnsafeProjectPath(
            "项目目录不在当前 activeDataRoot/projects/ 下".to_string(),
        ));
    }

    Ok(())
}

fn read_draft_title(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str::<ChapterDraftMetadata>(&content).ok())
        .map(|metadata| metadata.title)
}

fn count_words_for_canon(content: &str) -> usize {
    content
        .chars()
        .filter(|character| !character.is_whitespace())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_store::{CreateProjectInput, ProjectStore};

    fn write_draft_files(project_root: &Path) {
        let drafts_dir = project_root.join("drafts");
        fs::write(
            drafts_dir.join("chapter-0001.md"),
            "# 第一章 裂缝事故\n\n裂天城的清晨被一声碎响劈开。\n",
        )
        .expect("write draft md");
        fs::write(
            drafts_dir.join("chapter-0001.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "第一章 裂缝事故",
                "targetWords": 2500,
                "userRequirement": "强化开篇钩子。",
                "generationMode": "standard",
                "status": "draft",
                "contentFile": "chapter-0001.md",
                "createdAt": "2026-05-27T00:00:00Z",
                "updatedAt": "2026-05-27T00:00:00Z"
            })
            .to_string(),
        )
        .expect("write draft json");
        fs::write(
            drafts_dir.join("chapter-0001.review.json"),
            serde_json::json!({
                "chapterNumber": 1,
                "title": "第一章 裂缝事故",
                "sourceDraftFile": "chapter-0001.md",
                "reviewMode": "standard",
                "status": "review",
                "overallResult": "可入库。",
                "summary": "草稿完整。",
                "continuityIssues": "无。",
                "characterIssues": "无。",
                "plotIssues": "无。",
                "pacingIssues": "无。",
                "styleIssues": "无。",
                "logicIssues": "无。",
                "forbiddenIssues": "无。",
                "outlineAlignment": "符合。",
                "revisionSuggestions": "无。",
                "positiveNotes": "开头清晰。",
                "reviewedAt": "2026-05-27T00:00:00Z"
            })
            .to_string(),
        )
        .expect("write review json");
    }

    #[test]
    fn import_canon_writes_only_chapters_and_advances_current_chapter() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(CreateProjectInput {
                name: "正史入库测试".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试".to_string(),
            })
            .expect("create project");
        write_draft_files(&project.root_path);

        let draft_md_path = project.root_path.join("drafts").join("chapter-0001.md");
        let draft_json_path = project.root_path.join("drafts").join("chapter-0001.json");
        let review_path = project
            .root_path
            .join("drafts")
            .join("chapter-0001.review.json");
        let bible_path = project.root_path.join("novel-bible.md");
        let memory_path = project.root_path.join("memory").join("characters.json");
        let draft_md_before = fs::read_to_string(&draft_md_path).expect("draft md before");
        let draft_json_before = fs::read_to_string(&draft_json_path).expect("draft json before");
        let review_before = fs::read_to_string(&review_path).expect("review before");
        let bible_before = fs::read_to_string(&bible_path).expect("bible before");
        let memory_before = fs::read_to_string(&memory_path).expect("memory before");

        let store = ChapterCanonStore::new(temp_dir.path());
        let imported = store
            .import_canon_chapter(ImportCanonChapterInput {
                project_id: project.id.clone(),
                chapter_number: 1,
                overwrite: false,
            })
            .expect("import canon");

        assert_eq!(imported.status, CANON_STATUS);
        assert_eq!(imported.content_file, "chapter-0001.md");
        assert_eq!(imported.source_draft_file, "chapter-0001.md");
        assert_eq!(imported.source_draft_meta_file, "chapter-0001.json");
        assert_eq!(imported.source_review_file, "chapter-0001.review.json");
        assert!(imported.word_count > 0);

        let canon_md_path = project.root_path.join("chapters").join("chapter-0001.md");
        let canon_json_path = project.root_path.join("chapters").join("chapter-0001.json");
        assert_eq!(
            fs::read_to_string(&canon_md_path).expect("canon md"),
            draft_md_before
        );
        let canon_json = fs::read_to_string(canon_json_path).expect("canon json");
        assert!(canon_json.contains("\"status\": \"canon\""));
        assert!(canon_json.contains("\"sourceReviewFile\": \"chapter-0001.review.json\""));
        assert!(!canon_json.contains("sk-"));

        assert_eq!(
            fs::read_to_string(draft_md_path).expect("draft md after"),
            draft_md_before
        );
        assert_eq!(
            fs::read_to_string(draft_json_path).expect("draft json after"),
            draft_json_before
        );
        assert_eq!(
            fs::read_to_string(review_path).expect("review after"),
            review_before
        );
        assert_eq!(
            fs::read_to_string(bible_path).expect("bible after"),
            bible_before
        );
        assert_eq!(
            fs::read_to_string(memory_path).expect("memory after"),
            memory_before
        );

        let reopened = project_store
            .open_project(&project.id)
            .expect("open project");
        assert_eq!(reopened.current_chapter, 1);
    }

    #[test]
    fn import_canon_requires_saved_review_and_overwrite_confirmation() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project_store = ProjectStore::new(temp_dir.path()).expect("project store");
        let project = project_store
            .create_project(CreateProjectInput {
                name: "正史覆盖测试".to_string(),
                genre: "玄幻".to_string(),
                summary: "测试".to_string(),
            })
            .expect("create project");
        write_draft_files(&project.root_path);

        let store = ChapterCanonStore::new(temp_dir.path());
        fs::remove_file(
            project
                .root_path
                .join("drafts")
                .join("chapter-0001.review.json"),
        )
        .expect("remove review");
        let review_error = store
            .import_canon_chapter(ImportCanonChapterInput {
                project_id: project.id.clone(),
                chapter_number: 1,
                overwrite: false,
            })
            .expect_err("review is required");
        assert_eq!(
            review_error.to_string(),
            "该草稿尚未完成章节质检，请先生成并保存质检报告后再入库。"
        );

        write_draft_files(&project.root_path);
        store
            .import_canon_chapter(ImportCanonChapterInput {
                project_id: project.id.clone(),
                chapter_number: 1,
                overwrite: false,
            })
            .expect("first import");
        let overwrite_error = store
            .import_canon_chapter(ImportCanonChapterInput {
                project_id: project.id,
                chapter_number: 1,
                overwrite: false,
            })
            .expect_err("overwrite confirmation is required");
        assert_eq!(
            overwrite_error.to_string(),
            "目标正史章节已存在，需要确认覆盖。"
        );
    }
}
