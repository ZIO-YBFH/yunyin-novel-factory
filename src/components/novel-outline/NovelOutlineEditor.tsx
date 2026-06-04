import type { NovelOutline } from "../../types/novelOutline";

type NovelOutlineEditorProps = {
  outline: NovelOutline;
  disabled: boolean;
  saving: boolean;
  onChange: (outline: NovelOutline) => void;
  onSave: () => Promise<void>;
};

const fields: Array<{
  key: keyof NovelOutline;
  label: string;
  rows: number;
}> = [
  { key: "designSourceSummary", label: "小说设计来源摘要", rows: 3 },
  { key: "settingSourceSummary", label: "项目设定来源摘要", rows: 3 },
  { key: "userRequirement", label: "用户补充大纲要求", rows: 3 },
  { key: "wholeBookMainline", label: "全书主线粗纲", rows: 4 },
  { key: "volumeStructure", label: "分卷 / 阶段结构", rows: 4 },
  { key: "first30ChaptersOutline", label: "前 30 章中纲", rows: 6 },
  { key: "next5ChaptersDetailedOutline", label: "未来 5 章细纲", rows: 6 },
  { key: "nextChapterDirection", label: "下一章方向提示", rows: 3 },
  { key: "keyPayoffPlan", label: "关键爽点安排", rows: 4 },
  { key: "foreshadowingPlan", label: "关键伏笔安排", rows: 4 },
  { key: "conflictEscalationPath", label: "核心冲突升级路径", rows: 4 },
  { key: "continuityConstraints", label: "不能违背的设定约束", rows: 4 },
  {
    key: "blueprintSummaryForWriting",
    label: "后续单章创作可读取的蓝图摘要",
    rows: 4,
  },
];

export default function NovelOutlineEditor({
  outline,
  disabled,
  saving,
  onChange,
  onSave,
}: NovelOutlineEditorProps) {
  function updateField(key: keyof NovelOutline, value: string) {
    onChange({ ...outline, [key]: value });
  }

  return (
    <section className="outline-generation-editor" data-ui-section="outline-generation-editor">
      <div className="section-heading">
        <h2>大纲蓝图草案</h2>
      </div>

      <p className="section-note">
        前 30 章只保留中纲，未来 5 章只保留细纲，下一章只给方向提示；这里不写正文、不写完整场景卡。
      </p>

      <div className="outline-generation-field-list">
        {fields.map((field) => (
          <div className="form-row outline-generation-field" key={field.key}>
            <label className="form-label" htmlFor={`outline-generation-${field.key}`}>
              {field.label}
            </label>
            <textarea
              id={`outline-generation-${field.key}`}
              className="form-textarea"
              value={String(outline[field.key] ?? "")}
              onChange={(event) => updateField(field.key, event.target.value)}
              disabled={disabled || saving}
              rows={field.rows}
            />
          </div>
        ))}
      </div>

      <dl className="outline-generation-meta">
        <div>
          <dt>生成模式</dt>
          <dd>{outline.generationMode || "未记录"}</dd>
        </div>
        <div>
          <dt>更新时间</dt>
          <dd>{outline.updatedAt || "尚未保存"}</dd>
        </div>
      </dl>

      <button className="primary-action" type="button" disabled={disabled || saving} onClick={onSave}>
        {saving ? "保存中..." : "保存大纲蓝图"}
      </button>
    </section>
  );
}
