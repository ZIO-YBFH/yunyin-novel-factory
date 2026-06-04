import { FormEvent } from "react";

type IdeaInputFormProps = {
  idea: string;
  disabled: boolean;
  generating: boolean;
  onIdeaChange: (idea: string) => void;
  onGenerate: () => Promise<void>;
};

export default function IdeaInputForm({
  idea,
  disabled,
  generating,
  onIdeaChange,
  onGenerate,
}: IdeaInputFormProps) {
  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onGenerate();
  }

  return (
    <form className="novel-design-idea-form" data-ui-section="novel-design-idea" onSubmit={handleSubmit}>
      <div className="form-row">
        <label className="form-label" htmlFor="novel-design-idea">
          小说初始想法
        </label>
        <textarea
          id="novel-design-idea"
          className="form-textarea"
          value={idea}
          onChange={(event) => onIdeaChange(event.target.value)}
          disabled={disabled || generating}
          rows={6}
          placeholder="例如：一个底层符师发现自己修补天幕时会失去记忆。"
        />
      </div>

      <p className="section-note">
        生成草案会调用“小说定位”模块绑定的 Provider；生成结果不会自动写入项目文件，需要手动保存。
      </p>

      <button
        className="primary-action"
        type="submit"
        disabled={disabled || generating || !idea.trim()}
      >
        {generating ? "生成中..." : "生成小说设计草案"}
      </button>
    </form>
  );
}
