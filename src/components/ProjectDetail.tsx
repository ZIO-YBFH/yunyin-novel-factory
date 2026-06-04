import { FormEvent, useEffect, useState } from "react";
import type { Project, UpdateProjectInput } from "../types/project";

type ProjectDetailProps = {
  project?: Project;
  disabled: boolean;
  onSaveProject: (projectId: string, input: UpdateProjectInput) => Promise<void>;
  onDeleteProject: (project: Project) => Promise<void>;
};

export default function ProjectDetail({
  project,
  disabled,
  onSaveProject,
  onDeleteProject,
}: ProjectDetailProps) {
  const [name, setName] = useState("");
  const [genre, setGenre] = useState("");
  const [summary, setSummary] = useState("");
  const [currentChapter, setCurrentChapter] = useState(0);

  useEffect(() => {
    setName(project?.name ?? "");
    setGenre(project?.genre ?? "");
    setSummary(project?.summary ?? "");
    setCurrentChapter(project?.currentChapter ?? 0);
  }, [project]);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!project) {
      return;
    }

    await onSaveProject(project.id, {
      name,
      genre,
      summary,
      currentChapter,
    });
  }

  if (!project) {
    return (
      <section className="project-detail-panel" data-ui-section="project-detail-empty">
        <div className="empty-state">
          请选择已有项目，或创建一个新的小说项目。
        </div>
      </section>
    );
  }

  return (
    <section className="project-detail-panel" data-ui-section="project-detail">
      <div className="section-heading">
        <h2>项目基础信息</h2>
      </div>

      <form className="project-detail-form" onSubmit={handleSubmit}>
        <div className="form-row">
          <label className="form-label" htmlFor="detail-project-name">
            项目名称
          </label>
          <input
            id="detail-project-name"
            className="form-input"
            value={name}
            onChange={(event) => setName(event.target.value)}
            disabled={disabled}
            required
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="detail-project-genre">
            类型赛道
          </label>
          <input
            id="detail-project-genre"
            className="form-input"
            value={genre}
            onChange={(event) => setGenre(event.target.value)}
            disabled={disabled}
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="detail-project-current-chapter">
            当前章节进度
          </label>
          <input
            id="detail-project-current-chapter"
            className="form-input"
            min={0}
            type="number"
            value={currentChapter}
            onChange={(event) => setCurrentChapter(Number(event.target.value))}
            disabled={disabled}
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="detail-project-summary">
            项目简介
          </label>
          <textarea
            id="detail-project-summary"
            className="form-textarea"
            value={summary}
            onChange={(event) => setSummary(event.target.value)}
            disabled={disabled}
            rows={5}
          />
        </div>

        <dl className="project-paths">
          <div>
            <dt>本地路径</dt>
            <dd>{project.rootPath}</dd>
          </div>
          <div>
            <dt>创建时间</dt>
            <dd>{project.createdAt}</dd>
          </div>
          <div>
            <dt>更新时间</dt>
            <dd>{project.updatedAt}</dd>
          </div>
        </dl>

        <div className="project-detail-actions">
          <button className="primary-action" type="submit" disabled={disabled || !name.trim()}>
            保存基础信息
          </button>
          <button
            className="secondary-action danger-action"
            type="button"
            disabled={disabled}
            onClick={() => onDeleteProject(project)}
          >
            删除项目
          </button>
        </div>
      </form>
    </section>
  );
}
