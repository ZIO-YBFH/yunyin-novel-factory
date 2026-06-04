import { useEffect, useState } from "react";
import {
  getCanonChapter,
  importCanonChapter,
  prepareCanonImport,
} from "../../services/chapterCanonService";
import type { CanonChapter, CanonImportPreview } from "../../types/chapterCanon";
import type { Project } from "../../types/project";
import ChapterCanonForm from "./ChapterCanonForm";
import ChapterCanonViewer from "./ChapterCanonViewer";

type ChapterCanonPanelProps = {
  project?: Project;
  disabled: boolean;
  onProjectChanged: (projectId: string) => Promise<void>;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function ChapterCanonPanel({
  project,
  disabled,
  onProjectChanged,
}: ChapterCanonPanelProps) {
  const [chapterNumber, setChapterNumber] = useState("1");
  const [preview, setPreview] = useState<CanonImportPreview | null>(null);
  const [canonChapter, setCanonChapter] = useState<CanonChapter | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [isImporting, setIsImporting] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始正史入库。",
  });

  useEffect(() => {
    setPreview(null);
    setCanonChapter(null);
    setNotice({
      type: project ? "info" : "error",
      message: project
        ? "请输入章节号并读取入库预览。入库前必须已有草稿正文、草稿元信息和章节质检报告。"
        : "请先在项目管理中打开一个小说项目。",
    });
  }, [project?.id]);

  async function handleLoadPreview() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }

    setIsLoading(true);
    try {
      const [nextPreview, storedCanon] = await Promise.all([
        prepareCanonImport(project.id, parsedChapterNumber),
        getCanonChapter(project.id, parsedChapterNumber),
      ]);
      setPreview(nextPreview);
      setCanonChapter(storedCanon);
      setNotice({
        type: previewReady(nextPreview) ? "info" : "error",
        message: previewNotice(nextPreview),
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsLoading(false);
    }
  }

  async function handleImportCanon() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }

    setIsImporting(true);
    try {
      const nextPreview = preview?.chapterNumber === parsedChapterNumber
        ? preview
        : await prepareCanonImport(project.id, parsedChapterNumber);
      setPreview(nextPreview);
      if (!previewReady(nextPreview)) {
        setNotice({ type: "error", message: previewNotice(nextPreview) });
        return;
      }

      if (nextPreview.canonExists) {
        const confirmed = window.confirm(
          "该章节已存在正史版本。确认覆盖后将替换正式章节文件，但不会删除草稿和质检报告。",
        );
        if (!confirmed) {
          setNotice({ type: "info", message: "已取消覆盖，原正史章节未修改。" });
          return;
        }
      }

      const imported = await importCanonChapter({
        projectId: project.id,
        chapterNumber: parsedChapterNumber,
        overwrite: nextPreview.canonExists,
      });
      setCanonChapter(imported);
      const refreshedPreview = await prepareCanonImport(project.id, parsedChapterNumber);
      setPreview(refreshedPreview);
      await onProjectChanged(project.id);
      setNotice({
        type: "info",
        message: `第 ${parsedChapterNumber} 章已入库到 chapters/${imported.contentFile}。`,
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsImporting(false);
    }
  }

  if (!project) {
    return (
      <section className="chapter-canon-panel" data-ui-section="chapter-canon-empty">
        <div className="section-heading">
          <h2>正史入库</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isLoading || isImporting;

  return (
    <section className="chapter-canon-panel" data-ui-section="chapter-canon-panel">
      <div className="section-heading">
        <h2>正史入库</h2>
      </div>

      <p className="section-note">
        正史入库会把草稿确认为正式章节，但不会自动更新记忆账本。本轮不调用模型、不改写草稿、不删除草稿或质检报告。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      <ChapterCanonForm
        chapterNumber={chapterNumber}
        disabled={busy}
        loading={isLoading}
        importing={isImporting}
        onChapterNumberChange={setChapterNumber}
        onLoadPreview={handleLoadPreview}
        onImportCanon={handleImportCanon}
      />

      {preview ? <CanonImportPreviewBlock preview={preview} /> : null}

      <ChapterCanonViewer canonChapter={canonChapter} />
    </section>
  );
}

function CanonImportPreviewBlock({ preview }: { preview: CanonImportPreview }) {
  return (
    <section className="chapter-canon-preview" data-ui-section="chapter-canon-preview">
      <div className="section-heading">
        <h2>入库预览</h2>
      </div>

      <dl className="chapter-canon-meta">
        <PreviewRow label="章节号" value={String(preview.chapterNumber)} />
        <PreviewRow label="章节标题" value={preview.title || "未填写"} />
        <PreviewRow label="草稿正文" value={fileStatus(preview.draftMarkdownExists, preview.draftFile)} />
        <PreviewRow label="草稿元信息" value={fileStatus(preview.draftMetadataExists, preview.draftMetaFile)} />
        <PreviewRow label="质检报告" value={fileStatus(preview.reviewExists, preview.reviewFile)} />
        <PreviewRow label="目标正史正文" value={preview.canonContentFile} />
        <PreviewRow label="目标正史元信息" value={preview.canonMetaFile} />
        <PreviewRow label="是否已有正史章节" value={preview.canonExists ? "已存在，入库前需要确认覆盖" : "不存在"} />
        <PreviewRow label="当前 currentChapter" value={String(preview.currentChapter)} />
        <PreviewRow label="入库后 currentChapter" value={String(preview.nextCurrentChapter)} />
      </dl>
    </section>
  );
}

function PreviewRow({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
}

function fileStatus(exists: boolean, filename: string) {
  return exists ? `存在：${filename}` : `缺失：${filename}`;
}

function previewReady(preview: CanonImportPreview) {
  return preview.draftMarkdownExists && preview.draftMetadataExists && preview.reviewExists;
}

function previewNotice(preview: CanonImportPreview) {
  if (!preview.draftMarkdownExists) {
    return `缺少草稿正文 drafts/${preview.draftFile}，请先在“单章创作”中保存草稿。`;
  }
  if (!preview.draftMetadataExists) {
    return `缺少草稿元信息 drafts/${preview.draftMetaFile}，请先在“单章创作”中保存草稿。`;
  }
  if (!preview.reviewExists) {
    return "该草稿尚未完成章节质检，请先生成并保存质检报告后再入库。";
  }
  if (preview.canonExists) {
    return "入库前置文件齐全，但目标正史章节已存在。点击确认入库时需要再次确认覆盖。";
  }
  return "入库前置文件齐全，可以确认入库。";
}

function parsePositiveInteger(value: string): number | null {
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}
