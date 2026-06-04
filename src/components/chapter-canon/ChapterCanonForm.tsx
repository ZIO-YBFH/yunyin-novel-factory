import { FormEvent } from "react";

type ChapterCanonFormProps = {
  chapterNumber: string;
  disabled: boolean;
  loading: boolean;
  importing: boolean;
  onChapterNumberChange: (value: string) => void;
  onLoadPreview: () => Promise<void>;
  onImportCanon: () => Promise<void>;
};

export default function ChapterCanonForm({
  chapterNumber,
  disabled,
  loading,
  importing,
  onChapterNumberChange,
  onLoadPreview,
  onImportCanon,
}: ChapterCanonFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onImportCanon();
  }

  return (
    <form className="chapter-canon-form" data-ui-section="chapter-canon-form" onSubmit={handleSubmit}>
      <div className="form-row">
        <label className="form-label" htmlFor="chapter-canon-number">
          章节号
        </label>
        <input
          id="chapter-canon-number"
          className="form-input"
          type="number"
          min="1"
          step="1"
          value={chapterNumber}
          onChange={(event) => onChapterNumberChange(event.target.value)}
          disabled={disabled || loading || importing}
        />
      </div>

      <p className="section-note">
        正史入库只读取对应草稿和质检报告，不调用模型，不自动改写正文，不更新记忆账本。
      </p>

      <div className="chapter-canon-actions">
        <button
          className="secondary-action"
          type="button"
          disabled={disabled || loading || importing}
          onClick={onLoadPreview}
        >
          {loading ? "读取中..." : "读取入库预览"}
        </button>
        <button className="primary-action" type="submit" disabled={disabled || loading || importing}>
          {importing ? "入库中..." : "确认入库"}
        </button>
      </div>
    </form>
  );
}
