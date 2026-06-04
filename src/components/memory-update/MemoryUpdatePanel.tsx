import { useEffect, useState } from "react";
import {
  generateMemoryUpdate,
  getMemoryUpdateState,
  saveMemoryUpdate,
} from "../../services/memoryUpdateService";
import type {
  MemoryGenerationMode,
  MemoryUpdateDraft,
  MemoryUpdateState,
} from "../../types/memoryUpdate";
import type { Project } from "../../types/project";
import MemoryUpdateEditor from "./MemoryUpdateEditor";
import MemoryUpdateForm from "./MemoryUpdateForm";

type MemoryUpdatePanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function MemoryUpdatePanel({ project, disabled }: MemoryUpdatePanelProps) {
  const [chapterNumber, setChapterNumber] = useState("1");
  const [generationMode, setGenerationMode] = useState<MemoryGenerationMode>("standard");
  const [state, setState] = useState<MemoryUpdateState | null>(null);
  const [draft, setDraft] = useState<MemoryUpdateDraft | null>(null);
  const [rawResponse, setRawResponse] = useState("");
  const [isLoadingState, setIsLoadingState] = useState(false);
  const [isGenerating, setIsGenerating] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始更新记忆账本。",
  });

  useEffect(() => {
    setState(null);
    setDraft(null);
    setRawResponse("");
    setNotice({
      type: project ? "info" : "error",
      message: project
        ? "请输入章节号并读取正史章节状态。只有 chapters/ 中的正式章节会进入记忆。"
        : "请先在项目管理中打开一个小说项目。",
    });
  }, [project?.id]);

  async function handleLoadState() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }

    setIsLoadingState(true);
    try {
      const nextState = await getMemoryUpdateState(project.id, parsedChapterNumber);
      setState(nextState);
      setNotice({
        type: stateReady(nextState) ? "info" : "error",
        message: stateNotice(nextState),
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsLoadingState(false);
    }
  }

  async function handleGenerate() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }

    setIsGenerating(true);
    setNotice({ type: "info", message: "正在调用模型生成记忆更新草案，请稍候..." });
    try {
      const result = await generateMemoryUpdate({
        projectId: project.id,
        chapterNumber: parsedChapterNumber,
        generationMode,
      });
      if (!result.draft) {
        setRawResponse(result.rawResponse ?? "");
        setNotice({
          type: "error",
          message: result.error ?? "模型返回格式无法解析，请重试或调整输入。",
        });
        return;
      }
      setDraft(result.draft);
      setRawResponse("");
      setNotice({
        type: "info",
        message: "记忆更新草案已生成。确认后请点击保存写入 memory/。",
      });
      const nextState = await getMemoryUpdateState(project.id, parsedChapterNumber);
      setState(nextState);
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsGenerating(false);
    }
  }

  async function handleSaveDraft(nextDraft: MemoryUpdateDraft) {
    if (!project) {
      return;
    }

    const hasExistingMemory = state?.memoryFiles.some((file) => file.exists) ?? false;
    const confirmed = window.confirm(
      hasExistingMemory
        ? "确认保存记忆账本吗？此操作会把当前草案写入 memory/ 并可能覆盖已有记忆文件；不会修改 chapters/、drafts/、novel-bible.md 或 project.json。取消后不会写入 memory/。"
        : "确认保存记忆账本吗？此操作会把当前草案写入 memory/；不会修改 chapters/、drafts/、novel-bible.md 或 project.json。取消后不会写入 memory/。",
    );
    if (!confirmed) {
      setNotice({ type: "info", message: "已取消保存，memory/ 未修改。" });
      return;
    }

    setIsSaving(true);
    try {
      const saved = await saveMemoryUpdate({
        projectId: project.id,
        draft: nextDraft,
      });
      setDraft(saved);
      setRawResponse("");
      const nextState = await getMemoryUpdateState(project.id, saved.chapterNumber);
      setState(nextState);
      setNotice({
        type: "info",
        message: "记忆账本已保存到 memory/。本轮未修改 chapters/、drafts/、novel-bible.md 或 project.json。",
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsSaving(false);
    }
  }

  if (!project) {
    return (
      <section className="memory-update-panel" data-ui-section="memory-update-empty">
        <div className="section-heading">
          <h2>记忆账本</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isLoadingState || isGenerating || isSaving;

  return (
    <section className="memory-update-panel" data-ui-section="memory-update-panel">
      <div className="section-heading">
        <h2>记忆账本</h2>
      </div>

      <p className="section-note">
        记忆账本只根据正史章节更新，不读取未入库草稿。生成成功后先进入草案，点击保存后才会写入 memory/。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      {isGenerating ? (
        <div className="local-status-line" data-status="info">
          正在调用模型生成记忆更新草案，耗时可能较长。
        </div>
      ) : null}

      <MemoryUpdateForm
        chapterNumber={chapterNumber}
        generationMode={generationMode}
        disabled={busy}
        loadingState={isLoadingState}
        generating={isGenerating}
        onChapterNumberChange={setChapterNumber}
        onGenerationModeChange={setGenerationMode}
        onLoadState={handleLoadState}
        onGenerate={handleGenerate}
      />

      {state ? <MemoryUpdateStateBlock state={state} /> : null}

      {rawResponse ? (
        <section className="memory-update-raw-response" data-ui-section="memory-update-raw-response">
          <div className="section-heading">
            <h2>模型原始返回</h2>
          </div>
          <p className="section-note">
            当前返回无法解析为 JSON，内容仅临时显示在前端，未写入 memory/ 或日志。
          </p>
          <textarea className="form-textarea" value={rawResponse} readOnly rows={10} />
        </section>
      ) : null}

      {draft ? (
        <MemoryUpdateEditor
          draft={draft}
          disabled={busy}
          saving={isSaving}
          onSaveDraft={handleSaveDraft}
        />
      ) : (
        <div className="empty-state memory-update-no-draft">
          暂无记忆更新草案。读取正史章节状态并生成后，会在这里显示可编辑内容。
        </div>
      )}
    </section>
  );
}

function MemoryUpdateStateBlock({ state }: { state: MemoryUpdateState }) {
  return (
    <section className="memory-update-state" data-ui-section="memory-update-state">
      <div className="section-heading">
        <h2>正史与 memory 状态</h2>
      </div>

      <dl className="memory-update-meta">
        <StateRow label="章节号" value={String(state.chapterNumber)} />
        <StateRow
          label="正史正文"
          value={fileStatus(state.canonMarkdownExists, `chapters/${state.sourceChapterFile}`)}
        />
        <StateRow
          label="正史元信息"
          value={fileStatus(state.canonMetadataExists, `chapters/${state.sourceChapterMetaFile}`)}
        />
        <StateRow
          label="质检报告辅助参考"
          value={fileStatus(state.reviewExists, `drafts/${state.reviewFile}`)}
        />
      </dl>

      <div className="memory-file-status-list">
        {state.memoryFiles.map((file) => (
          <div className="memory-file-status" data-valid={file.valid} key={file.fileName}>
            <strong>{file.fileName}</strong>
            <span>{file.exists ? "存在" : "尚未创建"}</span>
            <span>{file.message}</span>
          </div>
        ))}
      </div>
    </section>
  );
}

function StateRow({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
}

function fileStatus(exists: boolean, path: string) {
  return exists ? `存在：${path}` : `缺少：${path}`;
}

function stateReady(state: MemoryUpdateState) {
  return state.canonMarkdownExists && state.canonMetadataExists && state.memoryFiles.every((file) => file.valid);
}

function stateNotice(state: MemoryUpdateState) {
  if (!state.canonMarkdownExists || !state.canonMetadataExists) {
    return "该章节尚未入库为正史，请先完成正史入库后再更新记忆账本。";
  }
  const invalidFile = state.memoryFiles.find((file) => !file.valid);
  if (invalidFile) {
    return `已有 memory 文件格式异常，请检查或备份后重试：${invalidFile.fileName}`;
  }
  return state.reviewExists
    ? "正史章节已存在，质检报告将作为辅助参考。可以生成记忆更新草案。"
    : "正史章节已存在，但未找到质检报告辅助参考。仍可生成记忆更新草案。";
}

function parsePositiveInteger(value: string): number | null {
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}
