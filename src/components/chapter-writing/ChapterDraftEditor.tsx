import type { ChapterDraft } from "../../types/chapterDraft";

type ChapterDraftEditorProps = {
  draft: ChapterDraft;
  disabled: boolean;
  saving: boolean;
  onChange: (draft: ChapterDraft) => void;
  onSave: () => Promise<void>;
};

export default function ChapterDraftEditor({
  draft,
  disabled,
  saving,
  onChange,
  onSave,
}: ChapterDraftEditorProps) {
  function updateContent(content: string) {
    onChange({ ...draft, content });
  }

  return (
    <section className="chapter-writing-editor" data-ui-section="chapter-writing-editor">
      <div className="section-heading">
        <h2>正文草稿</h2>
      </div>

      <p className="section-note">
        当前内容是草稿，不会自动写入 chapters/，不会自动更新记忆、项目圣经或当前章节进度。
      </p>

      <dl className="chapter-writing-meta">
        <div>
          <dt>章节号</dt>
          <dd>{draft.chapterNumber}</dd>
        </div>
        <div>
          <dt>草稿状态</dt>
          <dd>{draft.status || "draft"}</dd>
        </div>
        <div>
          <dt>保存文件</dt>
          <dd>{draft.contentFile || "尚未保存"}</dd>
        </div>
        <div>
          <dt>更新时间</dt>
          <dd>{draft.updatedAt || "尚未保存"}</dd>
        </div>
      </dl>

      <div className="form-row">
        <label className="form-label" htmlFor="chapter-writing-content">
          Markdown 正文草稿
        </label>
        <textarea
          id="chapter-writing-content"
          className="form-textarea chapter-writing-content"
          value={draft.content}
          onChange={(event) => updateContent(event.target.value)}
          disabled={disabled || saving}
          rows={22}
        />
      </div>

      <button className="primary-action" type="button" disabled={disabled || saving} onClick={onSave}>
        {saving ? "保存中..." : "保存草稿"}
      </button>
    </section>
  );
}
