import { FormEvent } from "react";
import type { MemoryGenerationMode } from "../../types/memoryUpdate";

type MemoryUpdateFormProps = {
  chapterNumber: string;
  generationMode: MemoryGenerationMode;
  disabled: boolean;
  loadingState: boolean;
  generating: boolean;
  onChapterNumberChange: (value: string) => void;
  onGenerationModeChange: (mode: MemoryGenerationMode) => void;
  onLoadState: () => Promise<void>;
  onGenerate: () => Promise<void>;
};

export default function MemoryUpdateForm({
  chapterNumber,
  generationMode,
  disabled,
  loadingState,
  generating,
  onChapterNumberChange,
  onGenerationModeChange,
  onLoadState,
  onGenerate,
}: MemoryUpdateFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onGenerate();
  }

  return (
    <form className="memory-update-form" data-ui-section="memory-update-form" onSubmit={handleSubmit}>
      <div className="form-grid">
        <div className="form-row">
          <label className="form-label" htmlFor="memory-update-chapter-number">
            章节号
          </label>
          <input
            id="memory-update-chapter-number"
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
          <label className="form-label" htmlFor="memory-update-generation-mode">
            生成模式
          </label>
          <select
            id="memory-update-generation-mode"
            className="form-input"
            value={generationMode}
            onChange={(event) => onGenerationModeChange(event.target.value as MemoryGenerationMode)}
            disabled={disabled || generating}
          >
            <option value="standard">标准模式</option>
            <option value="conservative">保守兼容模式</option>
          </select>
          <p className="form-help">
            保守兼容模式不发送 temperature、top_p 和输出 token 参数，并要求模型返回更短的 JSON。
          </p>
        </div>
      </div>

      <p className="section-note">
        记忆更新只读取 chapters/ 中的正史章节；drafts/ 草稿不能作为主内容来源。质检报告只作为辅助参考。
      </p>

      <div className="memory-update-actions">
        <button
          className="secondary-action"
          type="button"
          disabled={disabled || loadingState || generating}
          onClick={onLoadState}
        >
          {loadingState ? "读取中..." : "读取正史与 memory 状态"}
        </button>
        <button className="primary-action" type="submit" disabled={disabled || generating}>
          {generating ? "生成中..." : "生成记忆更新草案"}
        </button>
      </div>
    </form>
  );
}
