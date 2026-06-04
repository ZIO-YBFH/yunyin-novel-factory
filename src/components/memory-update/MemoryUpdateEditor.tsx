import { useEffect, useState } from "react";
import type { MemoryUpdateDraft } from "../../types/memoryUpdate";

type MemoryUpdateEditorProps = {
  draft: MemoryUpdateDraft;
  disabled: boolean;
  saving: boolean;
  onSaveDraft: (draft: MemoryUpdateDraft) => Promise<void>;
};

type EditableJsonKey =
  | "characters"
  | "timeline"
  | "foreshadows"
  | "payoffLedger"
  | "risks"
  | "styleProfile";

const JSON_FIELDS: Array<{ key: EditableJsonKey; label: string; rows: number }> = [
  { key: "characters", label: "characters.json", rows: 10 },
  { key: "timeline", label: "timeline.json", rows: 10 },
  { key: "foreshadows", label: "foreshadows.json", rows: 8 },
  { key: "payoffLedger", label: "payoff-ledger.json", rows: 8 },
  { key: "risks", label: "risks.json", rows: 8 },
  { key: "styleProfile", label: "style-profile.json", rows: 8 },
];

export default function MemoryUpdateEditor({
  draft,
  disabled,
  saving,
  onSaveDraft,
}: MemoryUpdateEditorProps) {
  const [globalSummaryMarkdown, setGlobalSummaryMarkdown] = useState(draft.globalSummaryMarkdown);
  const [jsonText, setJsonText] = useState<Record<EditableJsonKey, string>>(() =>
    draftToJsonText(draft),
  );
  const [localError, setLocalError] = useState("");

  useEffect(() => {
    setGlobalSummaryMarkdown(draft.globalSummaryMarkdown);
    setJsonText(draftToJsonText(draft));
    setLocalError("");
  }, [draft]);

  async function handleSave() {
    try {
      const parsedDraft = {
        ...draft,
        globalSummaryMarkdown,
        characters: JSON.parse(jsonText.characters),
        timeline: JSON.parse(jsonText.timeline),
        foreshadows: JSON.parse(jsonText.foreshadows),
        payoffLedger: JSON.parse(jsonText.payoffLedger),
        risks: JSON.parse(jsonText.risks),
        styleProfile: JSON.parse(jsonText.styleProfile),
      };
      setLocalError("");
      await onSaveDraft(parsedDraft);
    } catch (error) {
      setLocalError(
        error instanceof SyntaxError
          ? `JSON 编辑区格式不正确：${error.message}`
          : error instanceof Error
            ? error.message
            : String(error),
      );
    }
  }

  return (
    <section className="memory-update-editor" data-ui-section="memory-update-editor">
      <div className="section-heading">
        <h2>记忆更新草案</h2>
      </div>

      <p className="section-note">
        这里展示的是待保存草案。点击保存前不会写入 memory/；保存时后端会按稳定键增量合并，旧记录默认保留。
      </p>

      <dl className="memory-update-meta">
        <div>
          <dt>章节号</dt>
          <dd>{draft.chapterNumber}</dd>
        </div>
        <div>
          <dt>正史来源</dt>
          <dd>{draft.sourceChapterFile || "尚未生成"}</dd>
        </div>
        <div>
          <dt>生成模式</dt>
          <dd>{draft.generationMode || "standard"}</dd>
        </div>
        <div>
          <dt>更新时间</dt>
          <dd>{draft.updatedAt || "尚未保存"}</dd>
        </div>
      </dl>

      {localError ? (
        <div className="local-status-line" data-status="error">
          {localError}
        </div>
      ) : null}

      <div className="form-row">
        <label className="form-label" htmlFor="memory-global-summary">
          global-summary.md 标记区块内容
        </label>
        <textarea
          id="memory-global-summary"
          className="form-textarea"
          value={globalSummaryMarkdown}
          onChange={(event) => setGlobalSummaryMarkdown(event.target.value)}
          disabled={disabled || saving}
          rows={8}
        />
      </div>

      <div className="memory-json-editors">
        {JSON_FIELDS.map((field) => (
          <div className="form-row memory-json-field" key={field.key}>
            <label className="form-label" htmlFor={`memory-json-${field.key}`}>
              {field.label}
            </label>
            <textarea
              id={`memory-json-${field.key}`}
              className="form-textarea"
              value={jsonText[field.key]}
              onChange={(event) =>
                setJsonText((current) => ({ ...current, [field.key]: event.target.value }))
              }
              disabled={disabled || saving}
              rows={field.rows}
              spellCheck={false}
            />
          </div>
        ))}
      </div>

      <button
        className="primary-action"
        type="button"
        disabled={disabled || saving}
        onClick={handleSave}
      >
        {saving ? "保存中..." : "保存记忆账本"}
      </button>
    </section>
  );
}

function draftToJsonText(draft: MemoryUpdateDraft): Record<EditableJsonKey, string> {
  return {
    characters: JSON.stringify(draft.characters, null, 2),
    timeline: JSON.stringify(draft.timeline, null, 2),
    foreshadows: JSON.stringify(draft.foreshadows, null, 2),
    payoffLedger: JSON.stringify(draft.payoffLedger, null, 2),
    risks: JSON.stringify(draft.risks, null, 2),
    styleProfile: JSON.stringify(draft.styleProfile, null, 2),
  };
}
