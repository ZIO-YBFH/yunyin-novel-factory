import { FormEvent, useState } from "react";
import type { CreateProjectInput } from "../types/project";

type CreateProjectFormProps = {
  disabled: boolean;
  onSubmit: (input: CreateProjectInput) => Promise<void>;
};

export default function CreateProjectForm({ disabled, onSubmit }: CreateProjectFormProps) {
  const [name, setName] = useState("");
  const [genre, setGenre] = useState("");
  const [summary, setSummary] = useState("");

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onSubmit({
      name,
      genre,
      summary,
    });
    setName("");
    setGenre("");
    setSummary("");
  }

  return (
    <form className="create-project-form" data-ui-section="create-project" onSubmit={handleSubmit}>
      <div className="form-row">
        <label className="form-label" htmlFor="project-name">
          项目名称
        </label>
        <input
          id="project-name"
          className="form-input"
          value={name}
          onChange={(event) => setName(event.target.value)}
          disabled={disabled}
          required
        />
      </div>

      <div className="form-row">
        <label className="form-label" htmlFor="project-genre">
          类型赛道
        </label>
        <input
          id="project-genre"
          className="form-input"
          value={genre}
          onChange={(event) => setGenre(event.target.value)}
          disabled={disabled}
        />
      </div>

      <div className="form-row">
        <label className="form-label" htmlFor="project-summary">
          项目简介
        </label>
        <textarea
          id="project-summary"
          className="form-textarea"
          value={summary}
          onChange={(event) => setSummary(event.target.value)}
          disabled={disabled}
          rows={4}
        />
      </div>

      <button className="primary-action" type="submit" disabled={disabled || !name.trim()}>
        创建项目
      </button>
    </form>
  );
}
