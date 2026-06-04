#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_store::{CreateProjectInput, ProjectStore};
    use std::{fs, path::Path};

    fn create_project(temp_dir: &Path) -> crate::project_store::Project {
        ProjectStore::new(temp_dir)
            .expect("project store")
            .create_project(CreateProjectInput {
                name: "导出:测试/项目*".to_string(),
                genre: "玄幻".to_string(),
                summary: "导出测试".to_string(),
            })
            .expect("create project")
    }

    fn write_canon_chapter(project_root: &Path, chapter_number: i64, title: &str, content: &str) {
        let stem = format!("chapter-{chapter_number:04}");
        let chapters_dir = project_root.join("chapters");
        fs::write(chapters_dir.join(format!("{stem}.md")), content).expect("write canon md");
        fs::write(
            chapters_dir.join(format!("{stem}.json")),
            serde_json::json!({
                "chapterNumber": chapter_number,
                "title": title,
                "status": "canon",
                "contentFile": format!("{stem}.md"),
                "wordCount": content.chars().filter(|character| !character.is_whitespace()).count(),
                "updatedAt": "2026-06-04T00:00:00Z"
            })
            .to_string(),
        )
        .expect("write canon json");
    }

    #[test]
    fn preview_and_export_canon_collection_only_use_chapters() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project = create_project(temp_dir.path());
        write_canon_chapter(&project.root_path, 1, "第一章 正史", "# 第一章 正史\n\n正式正文。\n");
        fs::write(
            project.root_path.join("drafts").join("chapter-0002.md"),
            "草稿正文不应导出。",
        )
        .expect("write draft");

        let export_dir = temp_dir.path().join("用户 导出");
        let store = ExportStore::new(temp_dir.path());
        let preview = store
            .get_export_preview(ExportRequestInput {
                project_id: project.id.clone(),
                export_type: ExportType::CanonCollectionMarkdown,
                chapter_number: None,
                export_directory: export_dir.to_string_lossy().to_string(),
            })
            .expect("preview");

        assert!(preview.can_export);
        assert_eq!(preview.included_chapter_range, "第 1 章");
        assert_eq!(preview.source_files, vec!["chapters/chapter-0001.md"]);
        assert!(preview.target_file_name.ends_with(".md"));
        assert!(!preview.target_file_name.contains(':'));
        assert!(!preview.target_file_name.contains('/'));
        assert!(!preview.target_file_name.contains('*'));

        let result = store
            .export_project_content(ExportRequestInput {
                project_id: project.id,
                export_type: ExportType::CanonCollectionMarkdown,
                chapter_number: None,
                export_directory: export_dir.to_string_lossy().to_string(),
            })
            .expect("export");
        let content = fs::read_to_string(result.output_file).expect("export file");
        assert!(content.contains("正式正文"));
        assert!(!content.contains("草稿正文不应导出"));
        assert!(!content.contains("sk-"));
    }

    #[test]
    fn export_rejects_project_internal_directory() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let project = create_project(temp_dir.path());
        write_canon_chapter(&project.root_path, 1, "第一章", "正式正文。");

        let store = ExportStore::new(temp_dir.path());
        let error = store
            .get_export_preview(ExportRequestInput {
                project_id: project.id,
                export_type: ExportType::CanonCollectionMarkdown,
                chapter_number: None,
                export_directory: project.root_path.join("chapters").to_string_lossy().to_string(),
            })
            .expect_err("project internal export dir should be rejected");

        assert!(error.to_string().contains("导出目录不能位于项目内部敏感目录"));
    }
}
use crate::project_store::{Project, ProjectStore, StoreError};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("请先打开项目。")]
    ProjectRequired,
    #[error("章节号必须是正整数。")]
    InvalidChapterNumber,
    #[error("导出目录不能为空。")]
    EmptyExportDirectory,
    #[error("导出目录必须是绝对路径。")]
    ExportDirectoryMustBeAbsolute,
    #[error("导出目录不能是文件。")]
    ExportDirectoryIsFile,
    #[error("导出目录不能是系统根目录。")]
    ExportDirectoryIsRoot,
    #[error("导出目录不能位于项目内部敏感目录。")]
    ExportDirectoryInsideProjectData,
    #[error("导出目录不可写。")]
    ExportDirectoryNotWritable,
    #[error("暂无可导出的正史章节。")]
    NoCanonChapters,
    #[error("单章正史不存在。")]
    SingleCanonChapterMissing,
    #[error("正史正文存在但元信息缺失。")]
    CanonMetadataMissing,
    #[error("项目路径安全校验失败: {0}")]
    UnsafeProjectPath(String),
    #[error("项目错误: {0}")]
    ProjectStore(#[from] StoreError),
    #[error("文件系统错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),
}

pub type ExportResult<T> = Result<T, ExportError>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ExportType {
    CanonCollectionMarkdown,
    CanonCollectionTxt,
    SingleChapterMarkdown,
    ProjectMaterialsMarkdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequestInput {
    pub project_id: String,
    pub export_type: ExportType,
    #[serde(default)]
    pub chapter_number: Option<i64>,
    pub export_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreview {
    pub export_type: ExportType,
    pub project_name: String,
    pub target_directory: String,
    pub target_file_name: String,
    pub included_chapter_range: String,
    pub source_files: Vec<String>,
    pub estimated_word_count: usize,
    pub warnings: Vec<String>,
    pub can_export: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportProjectResult {
    pub export_type: ExportType,
    pub output_file: String,
    pub target_file_name: String,
    pub bytes_written: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
struct CanonChapterSource {
    chapter_number: i64,
    title: String,
    content_file: String,
    metadata_file: String,
    content: String,
    metadata_exists: bool,
}

pub struct ExportStore {
    data_root: PathBuf,
}

impl ExportStore {
    pub fn new(data_root: impl AsRef<Path>) -> Self {
        Self {
            data_root: data_root.as_ref().to_path_buf(),
        }
    }

    pub fn get_export_preview(&self, input: ExportRequestInput) -> ExportResult<ExportPreview> {
        let prepared = self.prepare_export(input)?;
        Ok(prepared.preview)
    }

    pub fn export_project_content(
        &self,
        input: ExportRequestInput,
    ) -> ExportResult<ExportProjectResult> {
        let prepared = self.prepare_export(input)?;
        if !prepared.preview.can_export {
            if prepared.preview.warnings.iter().any(|warning| warning == "暂无可导出的正史章节。")
            {
                return Err(ExportError::NoCanonChapters);
            }
            if prepared.preview.warnings.iter().any(|warning| warning == "单章正史不存在。")
            {
                return Err(ExportError::SingleCanonChapterMissing);
            }
            if prepared
                .preview
                .warnings
                .iter()
                .any(|warning| warning == "正史正文存在但元信息缺失。")
            {
                return Err(ExportError::CanonMetadataMissing);
            }
            return Err(ExportError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                "当前导出预览不可执行。",
            )));
        }

        let output_path = unique_output_path(
            &prepared.export_directory,
            &prepared.preview.target_file_name,
        );
        fs::write(&output_path, prepared.content.as_bytes())?;

        Ok(ExportProjectResult {
            export_type: prepared.preview.export_type,
            output_file: output_path.to_string_lossy().to_string(),
            target_file_name: output_path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or(&prepared.preview.target_file_name)
                .to_string(),
            bytes_written: prepared.content.as_bytes().len(),
            message: "导出成功。".to_string(),
        })
    }

    fn prepare_export(&self, input: ExportRequestInput) -> ExportResult<PreparedExport> {
        let project_id = input.project_id.trim();
        if project_id.is_empty() {
            return Err(ExportError::ProjectRequired);
        }

        let project = ProjectStore::new(&self.data_root)?.open_project(project_id)?;
        ensure_project_root_under_data_root(&self.data_root, &project.root_path)?;
        let export_directory =
            validate_export_directory(&input.export_directory, &self.data_root, &project.root_path)?;

        match input.export_type {
            ExportType::CanonCollectionMarkdown => {
                self.prepare_canon_collection(project, export_directory, false)
            }
            ExportType::CanonCollectionTxt => {
                self.prepare_canon_collection(project, export_directory, true)
            }
            ExportType::SingleChapterMarkdown => {
                self.prepare_single_chapter(project, export_directory, input.chapter_number)
            }
            ExportType::ProjectMaterialsMarkdown => {
                self.prepare_project_materials(project, export_directory)
            }
        }
    }

    fn prepare_canon_collection(
        &self,
        project: Project,
        export_directory: PathBuf,
        as_txt: bool,
    ) -> ExportResult<PreparedExport> {
        let chapters = read_canon_chapters(&project.root_path)?;
        let warnings = if chapters.is_empty() {
            vec!["暂无可导出的正史章节。".to_string()]
        } else {
            chapters
                .iter()
                .filter(|chapter| !chapter.metadata_exists)
                .map(|chapter| format!("{} 元信息缺失。", chapter.metadata_file))
                .collect()
        };
        let source_files = chapters
            .iter()
            .map(|chapter| chapter.content_file.clone())
            .collect::<Vec<_>>();
        let content = if as_txt {
            canon_collection_txt(&project, &chapters)
        } else {
            canon_collection_markdown(&project, &chapters)
        };
        let target_file_name = export_file_name(
            &project.name,
            if as_txt { "正史章节合集" } else { "正史章节合集" },
            if as_txt { "txt" } else { "md" },
        );

        Ok(PreparedExport {
            export_directory: export_directory.clone(),
            content,
            preview: ExportPreview {
                export_type: if as_txt {
                    ExportType::CanonCollectionTxt
                } else {
                    ExportType::CanonCollectionMarkdown
                },
                project_name: project.name,
                target_directory: export_directory.to_string_lossy().to_string(),
                target_file_name,
                included_chapter_range: chapter_range_label(&chapters),
                source_files,
                estimated_word_count: chapters.iter().map(|chapter| count_text_words(&chapter.content)).sum(),
                warnings,
                can_export: !chapters.is_empty(),
            },
        })
    }

    fn prepare_single_chapter(
        &self,
        project: Project,
        export_directory: PathBuf,
        chapter_number: Option<i64>,
    ) -> ExportResult<PreparedExport> {
        let chapter_number = valid_chapter_number(chapter_number)?;
        let stem = chapter_file_stem(chapter_number);
        let chapters_dir = project.root_path.join("chapters");
        let content_path = chapters_dir.join(format!("{stem}.md"));
        let metadata_path = chapters_dir.join(format!("{stem}.json"));
        let mut warnings = Vec::new();

        if !content_path.exists() {
            warnings.push("单章正史不存在。".to_string());
            let target_file_name =
                single_chapter_export_file_name(&project.name, chapter_number, "", "md");
            return Ok(PreparedExport {
                export_directory: export_directory.clone(),
                content: String::new(),
                preview: ExportPreview {
                    export_type: ExportType::SingleChapterMarkdown,
                    project_name: project.name,
                    target_directory: export_directory.to_string_lossy().to_string(),
                    target_file_name,
                    included_chapter_range: format!("第 {chapter_number} 章"),
                    source_files: Vec::new(),
                    estimated_word_count: 0,
                    warnings,
                    can_export: false,
                },
            });
        }
        if !metadata_path.exists() {
            warnings.push("正史正文存在但元信息缺失。".to_string());
            let content = fs::read_to_string(&content_path)?;
            let target_file_name =
                single_chapter_export_file_name(&project.name, chapter_number, "", "md");
            return Ok(PreparedExport {
                export_directory: export_directory.clone(),
                content: String::new(),
                preview: ExportPreview {
                    export_type: ExportType::SingleChapterMarkdown,
                    project_name: project.name,
                    target_directory: export_directory.to_string_lossy().to_string(),
                    target_file_name,
                    included_chapter_range: format!("第 {chapter_number} 章"),
                    source_files: vec![format!("chapters/{stem}.md")],
                    estimated_word_count: count_text_words(&content),
                    warnings,
                    can_export: false,
                },
            });
        }

        let content = fs::read_to_string(&content_path)?;
        let title = read_chapter_title(&metadata_path)
            .or_else(|| markdown_first_heading(&content))
            .unwrap_or_else(|| format!("第 {chapter_number} 章"));
        let target_file_name =
            single_chapter_export_file_name(&project.name, chapter_number, &title, "md");

        Ok(PreparedExport {
            export_directory: export_directory.clone(),
            content,
            preview: ExportPreview {
                export_type: ExportType::SingleChapterMarkdown,
                project_name: project.name,
                target_directory: export_directory.to_string_lossy().to_string(),
                target_file_name,
                included_chapter_range: format!("第 {chapter_number} 章"),
                source_files: vec![format!("chapters/{stem}.md")],
                estimated_word_count: count_text_words(&fs::read_to_string(content_path)?),
                warnings,
                can_export: true,
            },
        })
    }

    fn prepare_project_materials(
        &self,
        project: Project,
        export_directory: PathBuf,
    ) -> ExportResult<PreparedExport> {
        let mut warnings = Vec::new();
        let mut source_files = vec!["project.json".to_string()];
        let content = project_materials_markdown(&project, &mut source_files, &mut warnings)?;
        let target_file_name = export_file_name(&project.name, "项目资料包", "md");
        let estimated_word_count = count_text_words(&content);

        Ok(PreparedExport {
            export_directory: export_directory.clone(),
            content,
            preview: ExportPreview {
                export_type: ExportType::ProjectMaterialsMarkdown,
                project_name: project.name,
                target_directory: export_directory.to_string_lossy().to_string(),
                target_file_name,
                included_chapter_range: "项目资料包，不包含正文草稿。".to_string(),
                source_files,
                estimated_word_count,
                warnings,
                can_export: true,
            },
        })
    }
}

#[derive(Debug)]
struct PreparedExport {
    preview: ExportPreview,
    export_directory: PathBuf,
    content: String,
}

#[tauri::command]
pub fn get_export_preview(input: ExportRequestInput) -> Result<ExportPreview, String> {
    export_store()?
        .get_export_preview(input)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn export_project_content(input: ExportRequestInput) -> Result<ExportProjectResult, String> {
    export_store()?
        .export_project_content(input)
        .map_err(|error| error.to_string())
}

fn export_store() -> Result<ExportStore, String> {
    let data_root = ProjectStore::active_data_root().map_err(|error| error.to_string())?;
    Ok(ExportStore::new(data_root))
}

fn validate_export_directory(
    export_directory: &str,
    data_root: &Path,
    project_root: &Path,
) -> ExportResult<PathBuf> {
    let trimmed = export_directory.trim();
    if trimmed.is_empty() {
        return Err(ExportError::EmptyExportDirectory);
    }

    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(ExportError::ExportDirectoryMustBeAbsolute);
    }
    if path.exists() && path.is_file() {
        return Err(ExportError::ExportDirectoryIsFile);
    }
    if !path.exists() {
        fs::create_dir_all(&path)?;
    }

    let canonical = path.canonicalize()?;
    if canonical.parent().is_none() {
        return Err(ExportError::ExportDirectoryIsRoot);
    }
    if canonical.is_file() {
        return Err(ExportError::ExportDirectoryIsFile);
    }

    let canonical_data_root = data_root.canonicalize()?;
    let canonical_projects_root = data_root.join("projects").canonicalize()?;
    let canonical_project_root = project_root.canonicalize()?;
    let sensitive_dirs = [
        canonical_data_root.as_path(),
        canonical_projects_root.as_path(),
        canonical_project_root.as_path(),
    ];
    if sensitive_dirs.iter().any(|sensitive| canonical == *sensitive)
        || canonical.starts_with(&canonical_projects_root)
        || canonical.starts_with(&canonical_project_root)
    {
        return Err(ExportError::ExportDirectoryInsideProjectData);
    }

    let probe = canonical.join(format!(".yunyin-export-write-test-{}.tmp", Uuid::new_v4()));
    fs::write(&probe, "ok").map_err(|_| ExportError::ExportDirectoryNotWritable)?;
    fs::remove_file(&probe).map_err(|_| ExportError::ExportDirectoryNotWritable)?;

    Ok(canonical)
}

fn read_canon_chapters(project_root: &Path) -> ExportResult<Vec<CanonChapterSource>> {
    let chapters_dir = project_root.join("chapters");
    if !chapters_dir.exists() {
        return Ok(Vec::new());
    }

    let mut chapters = Vec::new();
    for entry in fs::read_dir(&chapters_dir)? {
        let entry = entry?;
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let Some(chapter_number) = chapter_number_from_markdown_file(file_name) else {
            continue;
        };
        let stem = chapter_file_stem(chapter_number);
        let metadata_path = chapters_dir.join(format!("{stem}.json"));
        let content = fs::read_to_string(&path)?;
        let title = read_chapter_title(&metadata_path)
            .or_else(|| markdown_first_heading(&content))
            .unwrap_or_else(|| format!("第 {chapter_number} 章"));
        chapters.push(CanonChapterSource {
            chapter_number,
            title,
            content_file: format!("chapters/{stem}.md"),
            metadata_file: format!("chapters/{stem}.json"),
            content,
            metadata_exists: metadata_path.exists(),
        });
    }
    chapters.sort_by_key(|chapter| chapter.chapter_number);
    Ok(chapters)
}

fn canon_collection_markdown(project: &Project, chapters: &[CanonChapterSource]) -> String {
    let mut content = format!("# {} 正史章节合集\n\n", project.name);
    for (index, chapter) in chapters.iter().enumerate() {
        if index > 0 {
            content.push_str("\n---\n\n");
        }
        content.push_str(&format!("## {}\n\n", chapter.title));
        content.push_str(chapter.content.trim());
        content.push('\n');
    }
    content
}

fn canon_collection_txt(project: &Project, chapters: &[CanonChapterSource]) -> String {
    let mut content = format!("{} 正史章节合集\n\n", project.name);
    for (index, chapter) in chapters.iter().enumerate() {
        if index > 0 {
            content.push_str("\n\n");
        }
        content.push_str(&chapter.title);
        content.push_str("\n\n");
        content.push_str(strip_markdown(&chapter.content).trim());
        content.push('\n');
    }
    content
}

fn project_materials_markdown(
    project: &Project,
    source_files: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> ExportResult<String> {
    let mut content = format!("# {} 项目资料包\n\n", project.name);
    content.push_str("## 项目基础信息\n\n");
    content.push_str(&format!(
        "- 项目名称：{}\n- 类型赛道：{}\n- 当前章节：{}\n- 简介：{}\n\n",
        project.name, project.genre, project.current_chapter, project.summary
    ));

    append_json_section(
        &mut content,
        &project.root_path,
        "novel-design.json",
        "小说设计",
        source_files,
        warnings,
    )?;
    append_json_section(
        &mut content,
        &project.root_path,
        "novel-setting.json",
        "项目设定",
        source_files,
        warnings,
    )?;
    append_json_section(
        &mut content,
        &project.root_path,
        "novel-outline.json",
        "大纲",
        source_files,
        warnings,
    )?;

    let memory_dir = project.root_path.join("memory");
    append_markdown_section(
        &mut content,
        &memory_dir,
        "global-summary.md",
        "记忆账本：全局摘要",
        "memory/global-summary.md",
        source_files,
        warnings,
    )?;

    for (file_name, title) in [
        ("characters.json", "记忆账本：角色"),
        ("timeline.json", "记忆账本：时间线"),
        ("foreshadows.json", "记忆账本：伏笔"),
        ("payoff-ledger.json", "记忆账本：爽点"),
        ("risks.json", "记忆账本：风险"),
        ("style-profile.json", "记忆账本：风格指纹"),
    ] {
        append_json_section_with_relative(
            &mut content,
            &memory_dir,
            file_name,
            title,
            &format!("memory/{file_name}"),
            source_files,
            warnings,
        )?;
    }

    Ok(content)
}

fn append_json_section(
    content: &mut String,
    root: &Path,
    file_name: &str,
    title: &str,
    source_files: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> ExportResult<()> {
    append_json_section_with_relative(content, root, file_name, title, file_name, source_files, warnings)
}

fn append_json_section_with_relative(
    content: &mut String,
    root: &Path,
    file_name: &str,
    title: &str,
    relative_file: &str,
    source_files: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> ExportResult<()> {
    let path = root.join(file_name);
    content.push_str(&format!("## {title}\n\n"));
    if !path.exists() {
        warnings.push(format!("{relative_file} 不存在。"));
        content.push_str("_未保存。_\n\n");
        return Ok(());
    }

    let raw = fs::read_to_string(&path)?;
    match serde_json::from_str::<Value>(&raw) {
        Ok(value) => {
            source_files.push(relative_file.to_string());
            content.push_str("```json\n");
            content.push_str(&serde_json::to_string_pretty(&value)?);
            content.push_str("\n```\n\n");
        }
        Err(_) => {
            warnings.push(format!("{relative_file} 格式异常，已跳过内容导出。"));
            content.push_str("_文件格式异常，未导出该文件内容。_\n\n");
        }
    }
    Ok(())
}

fn append_markdown_section(
    content: &mut String,
    root: &Path,
    file_name: &str,
    title: &str,
    relative_file: &str,
    source_files: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> ExportResult<()> {
    let path = root.join(file_name);
    content.push_str(&format!("## {title}\n\n"));
    if !path.exists() {
        warnings.push(format!("{relative_file} 不存在。"));
        content.push_str("_未保存。_\n\n");
        return Ok(());
    }
    source_files.push(relative_file.to_string());
    content.push_str(fs::read_to_string(path)?.trim());
    content.push_str("\n\n");
    Ok(())
}

fn read_chapter_title(path: &Path) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<Value>(&content).ok()?;
    value
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn markdown_first_heading(content: &str) -> Option<String> {
    content
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|value| !value.is_empty())
}

fn strip_markdown(content: &str) -> String {
    content
        .lines()
        .map(|line| {
            line.trim_start()
                .trim_start_matches('#')
                .replace("**", "")
                .replace('*', "")
                .replace('`', "")
                .replace('>', "")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn valid_chapter_number(chapter_number: Option<i64>) -> ExportResult<i64> {
    match chapter_number {
        Some(number) if number > 0 && number <= u32::MAX as i64 => Ok(number),
        _ => Err(ExportError::InvalidChapterNumber),
    }
}

fn chapter_number_from_markdown_file(file_name: &str) -> Option<i64> {
    let digits = file_name
        .strip_prefix("chapter-")?
        .strip_suffix(".md")?;
    if digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok().filter(|number| *number > 0)
}

fn chapter_file_stem(chapter_number: i64) -> String {
    format!("chapter-{chapter_number:04}")
}

fn chapter_range_label(chapters: &[CanonChapterSource]) -> String {
    match (chapters.first(), chapters.last()) {
        (Some(first), Some(last)) if first.chapter_number == last.chapter_number => {
            format!("第 {} 章", first.chapter_number)
        }
        (Some(first), Some(last)) => format!("第 {}-{} 章", first.chapter_number, last.chapter_number),
        _ => "暂无正史章节".to_string(),
    }
}

fn export_file_name(project_name: &str, label: &str, extension: &str) -> String {
    format!(
        "{}-{}-{}.{}",
        safe_file_part(project_name, "未命名项目", 80),
        safe_file_part(label, "导出", 40),
        export_timestamp(),
        extension
    )
}

fn single_chapter_export_file_name(
    project_name: &str,
    chapter_number: i64,
    title: &str,
    extension: &str,
) -> String {
    format!(
        "{}-第{chapter_number:04}章-{}-{}.{}",
        safe_file_part(project_name, "未命名项目", 60),
        safe_file_part(title, &format!("第{chapter_number:04}章"), 60),
        export_timestamp(),
        extension
    )
}

fn safe_file_part(value: &str, fallback: &str, max_chars: usize) -> String {
    let invalid_chars = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    let sanitized = value
        .chars()
        .map(|character| {
            if character.is_control()
                || invalid_chars.contains(&character)
                || matches!(character, '\r' | '\n' | '\t')
            {
                ' '
            } else {
                character
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let value = if sanitized.trim().is_empty() {
        fallback.to_string()
    } else {
        sanitized.trim().to_string()
    };
    value.chars().take(max_chars).collect()
}

fn export_timestamp() -> String {
    Utc::now().format("%Y%m%d-%H%M%S").to_string()
}

fn unique_output_path(export_directory: &Path, target_file_name: &str) -> PathBuf {
    let mut candidate = export_directory.join(target_file_name);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(target_file_name);
    let stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or("导出");
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("md");
    for index in 1..=999 {
        candidate = export_directory.join(format!("{stem}-{index}.{extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    candidate
}

fn count_text_words(content: &str) -> usize {
    content
        .chars()
        .filter(|character| !character.is_whitespace())
        .count()
}

fn ensure_project_root_under_data_root(data_root: &Path, project_root: &Path) -> ExportResult<()> {
    if project_root.as_os_str().is_empty() || !project_root.is_absolute() {
        return Err(ExportError::UnsafeProjectPath(
            "项目路径为空或不是绝对路径".to_string(),
        ));
    }

    let canonical_projects_root = data_root.join("projects").canonicalize()?;
    let canonical_project_root = project_root.canonicalize()?;
    if canonical_project_root.parent() != Some(canonical_projects_root.as_path()) {
        return Err(ExportError::UnsafeProjectPath(
            "项目目录不在当前 activeDataRoot/projects/ 下".to_string(),
        ));
    }

    Ok(())
}
