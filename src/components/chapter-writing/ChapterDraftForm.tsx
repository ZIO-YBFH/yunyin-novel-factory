import { FormEvent } from "react";
import type { ChapterGenerationMode } from "../../types/chapterDraft";

type ChapterDraftFormProps = {
  chapterNumber: string;
  title: string;
  targetWords: string;
  requirement: string;
  generationMode: ChapterGenerationMode;
  disabled: boolean;
  generating: boolean;
  loadingDraft: boolean;
  prerequisitesReady: boolean;
  onChapterNumberChange: (value: string) => void;
  onTitleChange: (value: string) => void;
  onTargetWordsChange: (value: string) => void;
  onRequirementChange: (value: string) => void;
  onGenerationModeChange: (mode: ChapterGenerationMode) => void;
  onGenerate: () => Promise<void>;
  onLoadDraft: () => Promise<void>;
};

export default function ChapterDraftForm({
  chapterNumber,
  title,
  targetWords,
  requirement,
  generationMode,
  disabled,
  generating,
  loadingDraft,
  prerequisitesReady,
  onChapterNumberChange,
  onTitleChange,
  onTargetWordsChange,
  onRequirementChange,
  onGenerationModeChange,
  onGenerate,
  onLoadDraft,
}: ChapterDraftFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onGenerate();
  }

  return (
    <form className="chapter-writing-form" data-ui-section="chapter-writing-form" onSubmit={handleSubmit}>
      <div className="form-grid">
        <div className="form-row">
          <label className="form-label" htmlFor="chapter-writing-number">
            章节号
          </label>
          <input
            id="chapter-writing-number"
            className="form-input"
            type="number"
            min="1"
            step="1"
            value={chapterNumber}
            onChange={(event) => onChapterNumberChange(event.target.value)}
            disabled={disabled || generating}
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="chapter-writing-target-words">
            目标字数
          </label>
          <input
            id="chapter-writing-target-words"
            className="form-input"
            type="number"
            min="1"
            step="100"
            value={targetWords}
            onChange={(event) => onTargetWordsChange(event.target.value)}
            disabled={disabled || generating}
          />
        </div>
      </div>

      <div className="form-row">
        <label className="form-label" htmlFor="chapter-writing-title">
          章节标题
        </label>
        <input
          id="chapter-writing-title"
          className="form-input"
          type="text"
          value={title}
          onChange={(event) => onTitleChange(event.target.value)}
          disabled={disabled || generating}
          placeholder="例如：第一章 裂缝事故"
        />
      </div>

      <div className="form-row">
        <label className="form-label" htmlFor="chapter-writing-mode">
          生成模式
        </label>
        <select
          id="chapter-writing-mode"
          className="form-input"
          value={generationMode}
          onChange={(event) => onGenerationModeChange(event.target.value as ChapterGenerationMode)}
          disabled={disabled || generating}
        >
          <option value="standard">标准模式</option>
          <option value="conservative">保守兼容模式</option>
        </select>
        <p className="form-help">
          保守兼容模式不发送 temperature、top_p 和输出 token 参数，目标字数只作为尽量接近的提示。
        </p>
      </div>

      <div className="form-row">
        <label className="form-label" htmlFor="chapter-writing-requirement">
          补充创作要求
        </label>
        <textarea
          id="chapter-writing-requirement"
          className="form-textarea"
          value={requirement}
          onChange={(event) => onRequirementChange(event.target.value)}
          disabled={disabled || generating || !prerequisitesReady}
          rows={5}
          placeholder="例如：强化开篇钩子，结尾留下小悬念；不要写成大纲或场景卡。"
        />
      </div>

      <p className="section-note">
        单章创作只读取 project.json、novel-design.json、novel-setting.json、novel-outline.json 和本表单内容；不会读取 drafts 中其他草稿、chapters、memory、logs、exports、质检文件或生成历史。
      </p>

      <div className="chapter-writing-actions">
        <button
          className="secondary-action"
          type="button"
          disabled={disabled || generating || loadingDraft}
          onClick={onLoadDraft}
        >
          {loadingDraft ? "读取中..." : "读取该章草稿"}
        </button>
        <button
          className="primary-action"
          type="submit"
          disabled={disabled || generating || !prerequisitesReady}
        >
          {generating ? "生成中……" : "生成正文草稿"}
        </button>
      </div>
    </form>
  );
}
