import type { NovelSetting } from "../../types/novelSetting";

type NovelSettingEditorProps = {
  setting: NovelSetting;
  disabled: boolean;
  saving: boolean;
  onChange: (setting: NovelSetting) => void;
  onSave: () => Promise<void>;
};

const fields: Array<{
  key: keyof NovelSetting;
  label: string;
  rows: number;
}> = [
  { key: "designSourceSummary", label: "基于小说设计的来源摘要", rows: 3 },
  { key: "worldOverview", label: "世界/背景概览", rows: 3 },
  { key: "coreRules", label: "核心规则", rows: 3 },
  { key: "protagonistDetail", label: "主角详细设定", rows: 3 },
  { key: "antagonistDetail", label: "反派或主要压力源详细设定", rows: 3 },
  { key: "supportingCharacters", label: "重要配角", rows: 3 },
  { key: "factions", label: "势力/组织/阵营", rows: 3 },
  { key: "keyLocations", label: "关键地点", rows: 3 },
  { key: "openingSituation", label: "开篇局势", rows: 3 },
  { key: "mainPlotDirection", label: "主线方向", rows: 3 },
  { key: "relationshipDynamics", label: "人物关系与冲突网", rows: 3 },
  { key: "styleGuide", label: "文风与叙事要求", rows: 3 },
  { key: "continuityRules", label: "长篇连续性规则", rows: 3 },
  { key: "characterNoBreakRules", label: "人物不能写崩的规则", rows: 3 },
  { key: "worldNoBreakRules", label: "世界观/规则体系不能写崩的规则", rows: 3 },
  { key: "forbiddenRules", label: "禁止事项", rows: 3 },
];

export default function NovelSettingEditor({
  setting,
  disabled,
  saving,
  onChange,
  onSave,
}: NovelSettingEditorProps) {
  function updateField(key: keyof NovelSetting, value: string) {
    onChange({ ...setting, [key]: value });
  }

  return (
    <section className="setting-generation-editor" data-ui-section="setting-generation-editor">
      <div className="section-heading">
        <h2>项目设定草案</h2>
      </div>

      <p className="section-note">
        “主线方向”只记录故事方向，不应写成章节目录或分卷大纲。
      </p>

      <div className="setting-generation-field-list">
        {fields.map((field) => (
          <div className="form-row setting-generation-field" key={field.key}>
            <label className="form-label" htmlFor={`setting-generation-${field.key}`}>
              {field.label}
            </label>
            <textarea
              id={`setting-generation-${field.key}`}
              className="form-textarea"
              value={String(setting[field.key] ?? "")}
              onChange={(event) => updateField(field.key, event.target.value)}
              disabled={disabled || saving}
              rows={field.rows}
            />
          </div>
        ))}
      </div>

      <dl className="setting-generation-meta">
        <div>
          <dt>更新时间</dt>
          <dd>{setting.updatedAt || "尚未保存"}</dd>
        </div>
      </dl>

      <button className="primary-action" type="button" disabled={disabled || saving} onClick={onSave}>
        {saving ? "保存中..." : "保存项目设定"}
      </button>
    </section>
  );
}
