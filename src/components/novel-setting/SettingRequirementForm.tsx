import { FormEvent } from "react";

type SettingRequirementFormProps = {
  requirement: string;
  disabled: boolean;
  generating: boolean;
  hasSavedDesign: boolean;
  onRequirementChange: (requirement: string) => void;
  onGenerate: () => Promise<void>;
};

export default function SettingRequirementForm({
  requirement,
  disabled,
  generating,
  hasSavedDesign,
  onRequirementChange,
  onGenerate,
}: SettingRequirementFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onGenerate();
  }

  return (
    <form
      className="setting-generation-requirement-form"
      data-ui-section="setting-generation-requirement"
      onSubmit={handleSubmit}
    >
      <div className="form-row">
        <label className="form-label" htmlFor="setting-generation-requirement">
          补充设定要求
        </label>
        <textarea
          id="setting-generation-requirement"
          className="form-textarea"
          value={requirement}
          onChange={(event) => onRequirementChange(event.target.value)}
          disabled={disabled || generating || !hasSavedDesign}
          rows={5}
          placeholder="例如：加强反派压迫感，补充前三个关键地点，但不要生成章节目录。"
        />
      </div>

      <p className="section-note">
        生成设定只读取已保存的小说设计、项目基础信息和本输入框内容；不会读取章节、草稿、记忆、日志或导出目录。
      </p>

      <button
        className="primary-action"
        type="submit"
        disabled={disabled || generating || !hasSavedDesign}
      >
        {generating ? "生成中……" : "生成项目设定草案"}
      </button>
    </form>
  );
}
