import { useEffect, useMemo, useState } from "react";
import { exportProjectContent, getExportPreview } from "../../services/exportService";
import type { ExportPreview, ExportProjectResult, ExportType } from "../../types/export";
import type { Project } from "../../types/project";

type ExportPanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

const EXPORT_TYPE_OPTIONS: Array<{ value: ExportType; label: string; description: string }> = [
  {
    value: "canonCollectionMarkdown",
    label: "正史章节合集 Markdown",
    description: "按章节号升序导出 chapters/ 正史正文。",
  },
  {
    value: "canonCollectionTxt",
    label: "正史章节合集 TXT",
    description: "按章节号升序导出纯文本合集。",
  },
  {
    value: "singleChapterMarkdown",
    label: "单章 Markdown",
    description: "只导出指定 chapters/ 正史章节。",
  },
  {
    value: "projectMaterialsMarkdown",
    label: "项目资料包 Markdown",
    description: "导出设计、设定、大纲和记忆摘要，不包含草稿正文。",
  },
];

export default function ExportPanel({ project, disabled }: ExportPanelProps) {
  const [exportType, setExportType] = useState<ExportType>("canonCollectionMarkdown");
  const [chapterNumber, setChapterNumber] = useState("1");
  const [exportDirectory, setExportDirectory] = useState("");
  const [preview, setPreview] = useState<ExportPreview | null>(null);
  const [result, setResult] = useState<ExportProjectResult | null>(null);
  const [isPreviewing, setIsPreviewing] = useState(false);
  const [isExporting, setIsExporting] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后设置导出类型和导出目录。",
  });

  useEffect(() => {
    setPreview(null);
    setResult(null);
    setNotice({
      type: project ? "info" : "error",
      message: project
        ? "请选择导出类型并输入导出目录，先预览范围再执行导出。"
        : "请先在项目管理中打开一个小说项目。",
    });
  }, [project?.id]);

  useEffect(() => {
    setPreview(null);
    setResult(null);
  }, [exportType, chapterNumber, exportDirectory]);

  const selectedOption = useMemo(
    () => EXPORT_TYPE_OPTIONS.find((option) => option.value === exportType),
    [exportType],
  );

  async function handlePreview() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const input = buildInput(project.id);
    if (!input) {
      return;
    }

    setIsPreviewing(true);
    setResult(null);
    try {
      const nextPreview = await getExportPreview(input);
      setPreview(nextPreview);
      setNotice({
        type: nextPreview.canExport ? "info" : "error",
        message: nextPreview.canExport ? "导出预览已生成。" : nextPreview.warnings[0] ?? "当前内容不可导出。",
      });
    } catch (error) {
      setNotice({ type: "error", message: formatError(error) });
    } finally {
      setIsPreviewing(false);
    }
  }

  async function handleExport() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const input = buildInput(project.id);
    if (!input) {
      return;
    }

    setIsExporting(true);
    setResult(null);
    try {
      const exported = await exportProjectContent(input);
      setResult(exported);
      const refreshedPreview = await getExportPreview(input);
      setPreview(refreshedPreview);
      setNotice({
        type: "info",
        message: `导出成功：${exported.outputFile}`,
      });
    } catch (error) {
      setNotice({ type: "error", message: `导出失败：${formatError(error)}` });
    } finally {
      setIsExporting(false);
    }
  }

  function buildInput(projectId: string) {
    if (!exportDirectory.trim()) {
      setNotice({ type: "error", message: "导出目录不能为空。" });
      return null;
    }
    const parsedChapterNumber = exportType === "singleChapterMarkdown"
      ? parsePositiveInteger(chapterNumber)
      : null;
    if (exportType === "singleChapterMarkdown" && !parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return null;
    }

    return {
      projectId,
      exportType,
      chapterNumber: parsedChapterNumber,
      exportDirectory,
    };
  }

  if (!project) {
    return (
      <section className="export-panel" data-ui-section="export-empty">
        <div className="section-heading">
          <h2>导出</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isPreviewing || isExporting;
  const canRunExport = Boolean(preview?.canExport) && !busy;

  return (
    <section className="export-panel" data-ui-section="export-panel">
      <div className="section-heading">
        <h2>导出</h2>
      </div>

      <p className="section-note">
        导出只读取当前 activeDataRoot 下的正式内容。正文导出只使用 chapters/ 正史章节，不读取 drafts/ 草稿、不导出 API Key、Provider 密钥或 logs。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      <form className="export-form" data-ui-section="export-form" onSubmit={(event) => event.preventDefault()}>
        <div className="form-row">
          <label className="form-label" htmlFor="export-type">
            导出类型
          </label>
          <select
            id="export-type"
            className="form-input"
            value={exportType}
            disabled={busy}
            onChange={(event) => setExportType(event.target.value as ExportType)}
          >
            {EXPORT_TYPE_OPTIONS.map((option) => (
              <option value={option.value} key={option.value}>
                {option.label}
              </option>
            ))}
          </select>
          {selectedOption ? <small>{selectedOption.description}</small> : null}
        </div>

        {exportType === "singleChapterMarkdown" ? (
          <div className="form-row">
            <label className="form-label" htmlFor="export-chapter-number">
              章节号
            </label>
            <input
              id="export-chapter-number"
              className="form-input"
              type="number"
              min="1"
              step="1"
              value={chapterNumber}
              disabled={busy}
              onChange={(event) => setChapterNumber(event.target.value)}
            />
          </div>
        ) : null}

        <div className="form-row">
          <label className="form-label" htmlFor="export-directory">
            导出目录
          </label>
          <input
            id="export-directory"
            className="form-input"
            type="text"
            value={exportDirectory}
            placeholder="例如 D:\导出\云音小说"
            disabled={busy}
            onChange={(event) => setExportDirectory(event.target.value)}
          />
          <small>请输入本地文件夹路径。目录安全性由后端校验；本轮不接入复杂文件夹选择器。</small>
        </div>

        <div className="export-actions">
          <button
            className="secondary-action"
            type="button"
            disabled={busy}
            onClick={handlePreview}
          >
            {isPreviewing ? "预览中..." : "导出前预览"}
          </button>
          <button
            className="primary-action"
            type="button"
            disabled={!canRunExport}
            onClick={handleExport}
          >
            {isExporting ? "导出中..." : "执行导出"}
          </button>
        </div>
      </form>

      {preview ? <ExportPreviewBlock preview={preview} /> : null}
      {result ? <ExportResultBlock result={result} /> : null}
    </section>
  );
}

function ExportPreviewBlock({ preview }: { preview: ExportPreview }) {
  return (
    <section className="export-preview" data-ui-section="export-preview">
      <div className="section-heading">
        <h2>导出范围预览</h2>
      </div>

      <dl className="export-preview-meta">
        <PreviewRow label="导出类型" value={exportTypeLabel(preview.exportType)} />
        <PreviewRow label="项目名" value={preview.projectName} />
        <PreviewRow label="目标目录" value={preview.targetDirectory} />
        <PreviewRow label="目标文件名" value={preview.targetFileName} />
        <PreviewRow label="章节范围" value={preview.includedChapterRange} />
        <PreviewRow label="字数估算" value={String(preview.estimatedWordCount)} />
        <PreviewRow label="是否可导出" value={preview.canExport ? "可以导出" : "不可导出"} />
      </dl>

      <div className="export-source-list">
        <h3>来源文件</h3>
        {preview.sourceFiles.length > 0 ? (
          <ul>
            {preview.sourceFiles.map((file) => (
              <li key={file}>{file}</li>
            ))}
          </ul>
        ) : (
          <p className="empty-state">暂无来源文件。</p>
        )}
      </div>

      {preview.warnings.length > 0 ? (
        <div className="export-warning-list" data-status="error">
          <h3>warnings</h3>
          <ul>
            {preview.warnings.map((warning) => (
              <li key={warning}>{warning}</li>
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}

function ExportResultBlock({ result }: { result: ExportProjectResult }) {
  return (
    <section className="export-result" data-ui-section="export-result">
      <div className="section-heading">
        <h2>导出结果</h2>
      </div>
      <dl className="export-preview-meta">
        <PreviewRow label="文件名" value={result.targetFileName} />
        <PreviewRow label="完整路径" value={result.outputFile} />
        <PreviewRow label="写入字节" value={String(result.bytesWritten)} />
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

function exportTypeLabel(exportType: ExportType) {
  return EXPORT_TYPE_OPTIONS.find((option) => option.value === exportType)?.label ?? exportType;
}

function parsePositiveInteger(value: string): number | null {
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}

function formatError(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
