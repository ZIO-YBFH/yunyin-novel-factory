import { useEffect, useState } from "react";
import { getChapterDraft } from "../../services/chapterDraftService";
import {
  generateChapterReview,
  getChapterReview,
  saveChapterReview,
} from "../../services/chapterReviewService";
import { getNovelDesign } from "../../services/novelDesignService";
import { getNovelOutline } from "../../services/novelOutlineService";
import { getNovelSetting } from "../../services/novelSettingService";
import type { ChapterReview, ChapterReviewMode } from "../../types/chapterReview";
import type { Project } from "../../types/project";
import ChapterReviewEditor from "./ChapterReviewEditor";
import ChapterReviewForm from "./ChapterReviewForm";

type ChapterReviewPanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function ChapterReviewPanel({ project, disabled }: ChapterReviewPanelProps) {
  const [chapterNumber, setChapterNumber] = useState("1");
  const [reviewMode, setReviewMode] = useState<ChapterReviewMode>("standard");
  const [review, setReview] = useState<ChapterReview | null>(null);
  const [rawResponse, setRawResponse] = useState("");
  const [hasSavedDesign, setHasSavedDesign] = useState(false);
  const [hasSavedSetting, setHasSavedSetting] = useState(false);
  const [hasSavedOutline, setHasSavedOutline] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isLoadingReview, setIsLoadingReview] = useState(false);
  const [isReviewing, setIsReviewing] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始章节质检。",
  });

  useEffect(() => {
    void loadPrerequisites();
  }, [project?.id]);

  async function loadPrerequisites() {
    if (!project) {
      setReview(null);
      setRawResponse("");
      setHasSavedDesign(false);
      setHasSavedSetting(false);
      setHasSavedOutline(false);
      setNotice({ type: "info", message: "请选择项目后开始章节质检。" });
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
      setReview(null);
      setRawResponse("");
      setNotice({
        type: designExists && settingExists && outlineExists ? "info" : "error",
        message: !designExists
          ? "请先在“小说设计”中生成并保存 novel-design.json。"
          : !settingExists
            ? "请先在“设定生成”中生成并保存 novel-setting.json。"
            : !outlineExists
              ? "请先在“大纲生成”中生成并保存 novel-outline.json。"
              : "已检测到小说设计、项目设定和大纲蓝图。请输入章节号并读取草稿。",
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

  async function handleLoadReview() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }
    const parsedChapterNumber = parsePositiveInteger(chapterNumber);
    if (!parsedChapterNumber) {
      setNotice({ type: "error", message: "章节号必须是正整数。" });
      return;
    }

    setIsLoadingReview(true);
    try {
      const [storedDraft, storedReview] = await Promise.all([
        getChapterDraft(project.id, parsedChapterNumber),
        getChapterReview(project.id, parsedChapterNumber),
      ]);
      if (!storedDraft) {
        setNotice({ type: "error", message: "缺少对应章节草稿，请先在“单章创作”中保存草稿。" });
        return;
      }
      if (!storedReview) {
        setReview(null);
        setRawResponse("");
        setNotice({ type: "info", message: "已读取到章节草稿，暂无已保存质检报告。" });
        return;
      }
      setReview(storedReview);
      setReviewMode(storedReview.reviewMode === "conservative" ? "conservative" : "standard");
      setRawResponse("");
      setNotice({ type: "info", message: "已读取本地质检报告。" });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsLoadingReview(false);
    }
  }

  async function handleGenerateReview() {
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

    setIsReviewing(true);
    setNotice({ type: "info", message: "正在生成章节质检报告，请稍候……" });
    try {
      const result = await generateChapterReview({
        projectId: project.id,
        chapterNumber: parsedChapterNumber,
        reviewMode,
      });
      if (!result.review) {
        setRawResponse(result.rawResponse ?? "");
        setNotice({
          type: "error",
          message: result.error ?? "模型返回格式无法解析，请重试或调整输入。",
        });
        return;
      }
      setReview(result.review);
      setRawResponse("");
      setNotice({
        type: "info",
        message: "质检报告已生成。确认后请点击保存质检报告写入 drafts/。",
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsReviewing(false);
    }
  }

  async function handleSaveReview() {
    if (!project || !review) {
      return;
    }

    setIsSaving(true);
    try {
      const saved = await saveChapterReview({
        projectId: project.id,
        review: {
          ...review,
          reviewMode,
          status: "review",
        },
      });
      setReview(saved);
      setRawResponse("");
      setNotice({
        type: "info",
        message: `质检报告已保存到 drafts/${saved.sourceDraftFile.replace(/\.md$/, ".review.json")}。`,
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
      <section className="chapter-review-panel" data-ui-section="chapter-review-empty">
        <div className="section-heading">
          <h2>章节质检</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const prerequisitesReady = hasSavedDesign && hasSavedSetting && hasSavedOutline;
  const busy = disabled || isLoading || isLoadingReview || isReviewing || isSaving;

  return (
    <section className="chapter-review-panel" data-ui-section="chapter-review-panel">
      <div className="section-heading">
        <h2>章节质检</h2>
      </div>

      <p className="section-note">
        章节质检报告仅供修改草稿参考，不代表正式入库。本轮不会自动改写正文，不写入 chapters/，不更新 memory/、novel-bible.md 或 currentChapter。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      {isReviewing ? (
        <div className="local-status-line" data-status="info">
          正在调用模型生成章节质检报告，耗时可能较长。
        </div>
      ) : null}

      <ChapterReviewForm
        chapterNumber={chapterNumber}
        reviewMode={reviewMode}
        disabled={busy}
        reviewing={isReviewing}
        loadingReview={isLoadingReview}
        prerequisitesReady={prerequisitesReady}
        onChapterNumberChange={setChapterNumber}
        onReviewModeChange={setReviewMode}
        onLoadReview={handleLoadReview}
        onGenerateReview={handleGenerateReview}
      />

      {rawResponse ? (
        <section className="chapter-review-raw-response" data-ui-section="chapter-review-raw-response">
          <div className="section-heading">
            <h2>模型原始返回</h2>
          </div>
          <p className="section-note">
            当前返回无法解析为 JSON，内容仅临时显示在前端，未写入项目文件或日志。
          </p>
          <textarea className="form-textarea" value={rawResponse} readOnly rows={10} />
        </section>
      ) : null}

      {review ? (
        <ChapterReviewEditor
          review={review}
          disabled={busy}
          saving={isSaving}
          onChange={setReview}
          onSave={handleSaveReview}
        />
      ) : (
        <div className="empty-state chapter-review-no-report">
          暂无质检报告。读取草稿并生成报告后，会在这里显示可编辑内容。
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
