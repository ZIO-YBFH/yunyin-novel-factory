import { FormEvent } from "react";

type OutlineRequirementFormProps = {
  requirement: string;
  disabled: boolean;
  generating: boolean;
  hasSavedDesign: boolean;
  hasSavedSetting: boolean;
  onRequirementChange: (requirement: string) => void;
  onGenerate: () => Promise<void>;
};

export default function OutlineRequirementForm({
  requirement,
  disabled,
  generating,
  hasSavedDesign,
  hasSavedSetting,
  onRequirementChange,
  onGenerate,
}: OutlineRequirementFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onGenerate();
  }

  const prerequisitesReady = hasSavedDesign && hasSavedSetting;

  return (
    <form
      className="outline-generation-requirement-form"
      data-ui-section="outline-generation-requirement"
      onSubmit={handleSubmit}
    >
      <div className="form-row">
        <label className="form-label" htmlFor="outline-generation-requirement">
          补充大纲要求
        </label>
        <textarea
          id="outline-generation-requirement"
          className="form-textarea"
          value={requirement}
          onChange={(event) => onRequirementChange(event.target.value)}
          disabled={disabled || generating || !prerequisitesReady}
          rows={5}
          placeholder="例如：前 30 章节奏更密，前 5 章强化开篇钩子，但不要写正文。"
        />
      </div>

      <p className="section-note">
        大纲生成只读取 project.json、novel-design.json、novel-setting.json 和本输入框内容；不会读取章节、草稿、记忆、日志、导出目录或生成历史。
      </p>

      <button
        className="primary-action"
        type="submit"
        disabled={disabled || generating || !prerequisitesReady}
      >
        {generating ? "生成中……" : "生成大纲草案"}
      </button>
    </form>
  );
}
