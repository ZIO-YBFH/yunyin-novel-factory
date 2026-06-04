import { useEffect, useState } from "react";
import {
  generateChapterDraft,
  getChapterDraft,
  saveChapterDraft,
} from "../../services/chapterDraftService";
import { getNovelDesign } from "../../services/novelDesignService";
import { getNovelOutline } from "../../services/novelOutlineService";
import { getNovelSetting } from "../../services/novelSettingService";
import type { ChapterDraft, ChapterGenerationMode } from "../../types/chapterDraft";
import type { Project } from "../../types/project";
import ChapterDraftEditor from "./ChapterDraftEditor";
import ChapterDraftForm from "./ChapterDraftForm";

type ChapterWritingPanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function ChapterWritingPanel({ project, disabled }: ChapterWritingPanelProps) {
  const [chapterNumber, setChapterNumber] = useState("1");
  const [title, setTitle] = useState("");
  const [targetWords, setTargetWords] = useState("2500");
  const [requirement, setRequirement] = useState("");
  const [generationMode, setGenerationMode] = useState<ChapterGenerationMode>("standard");
  const [draft, setDraft] = useState<ChapterDraft | null>(null);
  const [hasSavedDesign, setHasSavedDesign] = useState(false);
  const [hasSavedSetting, setHasSavedSetting] = useState(false);
  const [hasSavedOutline, setHasSavedOutline] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isLoadingDraft, setIsLoadingDraft] = useState(false);
  const [isGenerating, setIsGenerating] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始单章创作。",
  });

  useEffect(() => {
    void loadChapterWritingState();
  }, [project?.id]);

  async function loadChapterWritingState() {
    if (!project) {
      setDraft(null);
      setHasSavedDesign(false);
      setHasSavedSetting(false);
      setHasSavedOutline(false);
      setNotice({ type: "info", message: "请选择项目后开始单章创作。" });
      return;
    }

    setIsLoading(true);
    try {
      const [storedDesign, storedSetting, storedOutline] = await Promise.all([
        getNovelDesign(project.id),
        getNovelSetting(project.id),
        getNovelOutline(project.id),
      ]);
      const designExists = Boolean(storedDesign);
      const settingExists = Boolean(storedSetting);
      const outlineExists = Boolean(storedOutline);
      setHasSavedDesign(designExists);
      setHasSavedSetting(settingExists);
      setHasSavedOutline(outlineExists);
      setDraft(null);
      setNotice({
        type: designExists && settingExists && outlineExists ? "info" : "error",
        message: !designExists
          ? "请先在“小说设计”中生成并保存 novel-design.json。"
          : !settingExists
            ? "请先在“设定生成”中生成并保存 novel-setting.json。"
            : !outlineExists
              ? "请先在“大纲生成”中生成并保存 novel-outline.json。"
              : "已检测到小说设计、项目设定和大纲蓝图，可以生成单章正文草稿。",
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

  async function handleLoadDraft() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }

    setIsLoadingDraft(true);
    try {
      const storedDraft = await getChapterDraft(project.id, parsedChapterNumber);
      if (!storedDraft) {
        setDraft(null);
        setNotice({ type: "info", message: "该章节暂无已保存草稿。" });
        return;
      }
      applyDraftToForm(storedDraft);
      setDraft(storedDraft);
      setNotice({ type: "info", message: "已读取该章本地草稿。" });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsLoadingDraft(false);
    }
  }

  async function handleGenerate() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    if (!hasSavedDesign) {
      setNotice({ type: "error", message: "请先在“小说设计”中生成并保存 novel-design.json。" });
      return;
    }
    if (!hasSavedSetting) {
      setNotice({ type: "error", message: "请先在“设定生成”中生成并保存 novel-setting.json。" });
      return;
    }
    if (!hasSavedOutline) {
      setNotice({ type: "error", message: "请先在“大纲生成”中生成并保存 novel-outline.json。" });
      return;
    }

    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }
    const parsedTargetWords = parsePositiveInteger(targetWords);
    if (!parsedTargetWords) {
      setNotice({ type: "error", message: "目标字数必须是正整数。" });
      return;
    }

    setIsGenerating(true);
    setNotice({ type: "info", message: "正在生成正文草稿，请稍候……" });
    try {
      const generatedDraft = await generateChapterDraft({
        projectId: project.id,
        chapterNumber: parsedChapterNumber,
        title,
        targetWords: parsedTargetWords,
        requirement,
        generationMode,
      });
      setDraft(generatedDraft);
      setNotice({
        type: "info",
        message: "正文草稿已生成。确认后请点击保存草稿写入 drafts/，当前不会写入 chapters/。",
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsGenerating(false);
    }
  }

  async function handleSave() {
    if (!project || !draft) {
      return;
    }

    const parsedChapterNumber = parsePositiveInteger(String(draft.chapterNumber));
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }
    const parsedTargetWords = parsePositiveInteger(String(draft.targetWords));
    if (!parsedTargetWords) {
      setNotice({ type: "error", message: "目标字数必须是正整数。" });
      return;
    }

    setIsSaving(true);
    try {
      const existingDraft = await getChapterDraft(project.id, parsedChapterNumber);
      const overwrite = Boolean(existingDraft);
      if (overwrite) {
        const confirmed = window.confirm(
          `第 ${parsedChapterNumber} 章草稿已存在，确认覆盖 drafts/${existingDraft?.contentFile ?? draft.contentFile} 吗？`,
        );
        if (!confirmed) {
          setNotice({ type: "info", message: "已取消覆盖，原草稿未修改。" });
          return;
        }
      }

      const saved = await saveChapterDraft({
        projectId: project.id,
        draft: {
          ...draft,
          chapterNumber: parsedChapterNumber,
          targetWords: parsedTargetWords,
          title,
          userRequirement: requirement,
          generationMode,
          status: "draft",
        },
        overwrite,
      });
      applyDraftToForm(saved);
      setDraft(saved);
      setNotice({
        type: "info",
        message: `草稿已保存到 drafts/${saved.contentFile}，不会自动写入 chapters/。`,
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

  function applyDraftToForm(nextDraft: ChapterDraft) {
    setChapterNumber(String(nextDraft.chapterNumber));
    setTitle(nextDraft.title);
    setTargetWords(String(nextDraft.targetWords));
    setRequirement(nextDraft.userRequirement);
    setGenerationMode(
      nextDraft.generationMode === "conservative" ? "conservative" : "standard",
    );
  }

  if (!project) {
    return (
      <section className="chapter-writing-panel" data-ui-section="chapter-writing-empty">
        <div className="section-heading">
          <h2>单章创作</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const prerequisitesReady = hasSavedDesign && hasSavedSetting && hasSavedOutline;
  const busy = disabled || isLoading || isLoadingDraft || isGenerating || isSaving;

  return (
    <section className="chapter-writing-panel" data-ui-section="chapter-writing-panel">
      <div className="section-heading">
        <h2>单章创作</h2>
      </div>

      <p className="section-note">
        当前只生成单章正文草稿，保存到 drafts/。本轮不会写入 chapters/，不会更新 novel-bible.md、memory 或 currentChapter。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      {isGenerating ? (
        <div className="local-status-line" data-status="info">
          正在调用模型生成正文草稿，耗时可能较长。
        </div>
      ) : null}

      <ChapterDraftForm
        chapterNumber={chapterNumber}
        title={title}
        targetWords={targetWords}
        requirement={requirement}
        generationMode={generationMode}
        disabled={busy}
        generating={isGenerating}
        loadingDraft={isLoadingDraft}
        prerequisitesReady={prerequisitesReady}
        onChapterNumberChange={setChapterNumber}
        onTitleChange={setTitle}
        onTargetWordsChange={setTargetWords}
        onRequirementChange={setRequirement}
        onGenerationModeChange={setGenerationMode}
        onGenerate={handleGenerate}
        onLoadDraft={handleLoadDraft}
      />

      {draft ? (
        <ChapterDraftEditor
          draft={draft}
          disabled={busy}
          saving={isSaving}
          onChange={setDraft}
          onSave={handleSave}
        />
      ) : (
        <div className="empty-state chapter-writing-no-draft">
          暂无正文草稿。生成或读取已保存草稿后会在这里显示可编辑正文。
        </div>
      )}
    </section>
  );
}

function parsePositiveInteger(value: string): number | null {
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}
