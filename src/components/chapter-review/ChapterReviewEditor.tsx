import type { ChapterReview } from "../../types/chapterReview";

type ChapterReviewEditorProps = {
  review: ChapterReview;
  disabled: boolean;
  saving: boolean;
  onChange: (review: ChapterReview) => void;
  onSave: () => Promise<void>;
};

const REVIEW_FIELDS: Array<{
  key: keyof ChapterReview;
  label: string;
  rows?: number;
}> = [
  { key: "overallResult", label: "总体结论", rows: 3 },
  { key: "summary", label: "章节摘要", rows: 3 },
  { key: "continuityIssues", label: "连续性问题", rows: 3 },
  { key: "characterIssues", label: "人物问题", rows: 3 },
  { key: "plotIssues", label: "剧情问题", rows: 3 },
  { key: "pacingIssues", label: "节奏问题", rows: 3 },
  { key: "styleIssues", label: "文风问题", rows: 3 },
  { key: "logicIssues", label: "逻辑问题", rows: 3 },
  { key: "forbiddenIssues", label: "禁止事项问题", rows: 3 },
  { key: "outlineAlignment", label: "大纲承接情况", rows: 3 },
  { key: "revisionSuggestions", label: "具体修改建议", rows: 5 },
  { key: "positiveNotes", label: "正向评价", rows: 3 },
];

export default function ChapterReviewEditor({
  review,
  disabled,
  saving,
  onChange,
  onSave,
}: ChapterReviewEditorProps) {
  function updateField(key: keyof ChapterReview, value: string) {
    onChange({ ...review, [key]: value });
  }

  return (
    <section className="chapter-review-editor" data-ui-section="chapter-review-editor">
      <div className="section-heading">
        <h2>章节质检报告</h2>
      </div>

      <p className="section-note">
        质检报告仅供修改草稿参考，不代表正式入库。本轮只保存 review JSON，不会自动改写正文。
      </p>

      <dl className="chapter-review-meta">
        <div>
          <dt>章节号</dt>
          <dd>{review.chapterNumber}</dd>
        </div>
        <div>
          <dt>章节标题</dt>
          <dd>{review.title || "未填写"}</dd>
        </div>
        <div>
          <dt>源草稿</dt>
          <dd>{review.sourceDraftFile || "尚未保存"}</dd>
        </div>
        <div>
          <dt>报告状态</dt>
          <dd>{review.status || "review"}</dd>
        </div>
        <div>
          <dt>质检时间</dt>
          <dd>{review.reviewedAt || "尚未保存"}</dd>
        </div>
      </dl>

      <div className="chapter-review-field-list">
        {REVIEW_FIELDS.map((field) => (
          <div className="chapter-review-field form-row" key={field.key}>
            <label className="form-label" htmlFor={`chapter-review-${field.key}`}>
              {field.label}
            </label>
            <textarea
              id={`chapter-review-${field.key}`}
              className="form-textarea"
              value={String(review[field.key] ?? "")}
              onChange={(event) => updateField(field.key, event.target.value)}
              disabled={disabled || saving}
              rows={field.rows ?? 3}
            />
          </div>
        ))}
      </div>

      <button className="primary-action" type="button" disabled={disabled || saving} onClick={onSave}>
        {saving ? "保存中..." : "保存质检报告"}
      </button>
    </section>
  );
}
