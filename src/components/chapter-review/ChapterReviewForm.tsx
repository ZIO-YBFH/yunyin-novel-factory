import { FormEvent } from "react";
import type { ChapterReviewMode } from "../../types/chapterReview";

type ChapterReviewFormProps = {
  chapterNumber: string;
  reviewMode: ChapterReviewMode;
  disabled: boolean;
  reviewing: boolean;
  loadingReview: boolean;
  prerequisitesReady: boolean;
  onChapterNumberChange: (value: string) => void;
  onReviewModeChange: (mode: ChapterReviewMode) => void;
  onLoadReview: () => Promise<void>;
  onGenerateReview: () => Promise<void>;
};

export default function ChapterReviewForm({
  chapterNumber,
  reviewMode,
  disabled,
  reviewing,
  loadingReview,
  prerequisitesReady,
  onChapterNumberChange,
  onReviewModeChange,
  onLoadReview,
  onGenerateReview,
}: ChapterReviewFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onGenerateReview();
  }

  return (
    <form className="chapter-review-form" data-ui-section="chapter-review-form" onSubmit={handleSubmit}>
      <div className="form-grid">
        <div className="form-row">
          <label className="form-label" htmlFor="chapter-review-number">
            章节号
          </label>
          <input
            id="chapter-review-number"
            className="form-input"
            type="number"
            min="1"
            step="1"
            value={chapterNumber}
            onChange={(event) => onChapterNumberChange(event.target.value)}
            disabled={disabled || reviewing}
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="chapter-review-mode">
            生成模式
          </label>
          <select
            id="chapter-review-mode"
            className="form-input"
            value={reviewMode}
            onChange={(event) => onReviewModeChange(event.target.value as ChapterReviewMode)}
            disabled={disabled || reviewing}
          >
            <option value="standard">标准模式</option>
            <option value="conservative">保守兼容模式</option>
          </select>
          <p className="form-help">
            保守兼容模式不发送 temperature、top_p 和输出 token 参数，每个字段要求短文本。
          </p>
        </div>
      </div>

      <p className="section-note">
        章节质检只读取 project.json、novel-design.json、novel-setting.json、novel-outline.json、对应草稿 Markdown 与草稿 JSON。本轮不会修改草稿正文、chapters/、memory/、novel-bible.md 或 project.json。
      </p>

      <div className="chapter-review-actions">
        <button
          className="secondary-action"
          type="button"
          disabled={disabled || reviewing || loadingReview}
          onClick={onLoadReview}
        >
          {loadingReview ? "读取中..." : "读取草稿"}
        </button>
        <button
          className="primary-action"
          type="submit"
          disabled={disabled || reviewing || !prerequisitesReady}
        >
          {reviewing ? "质检中..." : "生成质检报告"}
        </button>
      </div>
    </form>
  );
}
