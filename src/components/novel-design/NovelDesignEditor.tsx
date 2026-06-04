import type { NovelDesign } from "../../types/novelDesign";

type NovelDesignEditorProps = {
  design: NovelDesign;
  disabled: boolean;
  saving: boolean;
  onChange: (design: NovelDesign) => void;
  onSave: () => Promise<void>;
};

const fields: Array<{
  key: keyof NovelDesign;
  label: string;
  rows: number;
}> = [
  { key: "idea", label: "用户原始想法", rows: 3 },
  { key: "genre", label: "类型赛道", rows: 2 },
  { key: "targetReaders", label: "目标读者", rows: 2 },
  { key: "platformStyle", label: "平台风格", rows: 2 },
  { key: "sellingPoint", label: "一句话卖点", rows: 2 },
  { key: "readerPromise", label: "读者情绪承诺", rows: 2 },
  { key: "openingHook", label: "开篇钩子", rows: 2 },
  { key: "emotionalHooks", label: "主要情绪钩子", rows: 3 },
  { key: "coreConflict", label: "核心冲突", rows: 3 },
  { key: "protagonist", label: "主角设定", rows: 3 },
  { key: "antagonistOrPressure", label: "反派或压力源", rows: 3 },
  { key: "worldRules", label: "世界规则", rows: 3 },
  { key: "writingStyle", label: "文风要求", rows: 3 },
  { key: "forbiddenRules", label: "禁止事项", rows: 3 },
];

export default function NovelDesignEditor({
  design,
  disabled,
  saving,
  onChange,
  onSave,
}: NovelDesignEditorProps) {
  function updateField(key: keyof NovelDesign, value: string) {
    onChange({ ...design, [key]: value });
  }

  return (
    <section className="novel-design-editor" data-ui-section="novel-design-editor">
      <div className="section-heading">
        <h2>小说设计草案</h2>
      </div>

      <div className="novel-design-field-list">
        {fields.map((field) => (
          <div className="form-row novel-design-field" key={field.key}>
            <label className="form-label" htmlFor={`novel-design-${field.key}`}>
              {field.label}
            </label>
            <textarea
              id={`novel-design-${field.key}`}
              className="form-textarea"
              value={String(design[field.key] ?? "")}
              onChange={(event) => updateField(field.key, event.target.value)}
              disabled={disabled || saving}
              rows={field.rows}
            />
          </div>
        ))}
      </div>

      <dl className="novel-design-meta">
        <div>
          <dt>更新时间</dt>
          <dd>{design.updatedAt || "尚未保存"}</dd>
        </div>
      </dl>

      <button className="primary-action" type="button" disabled={disabled || saving} onClick={onSave}>
        {saving ? "保存中..." : "保存小说设计"}
      </button>
    </section>
  );
}
