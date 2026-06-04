import type { Project } from "../types/project";

type ProjectListProps = {
  projects: Project[];
  activeProjectId?: string;
  disabled: boolean;
  onOpenProject: (projectId: string) => Promise<void>;
  onDeleteProject: (project: Project) => Promise<void>;
};

export default function ProjectList({
  projects,
  activeProjectId,
  disabled,
  onOpenProject,
  onDeleteProject,
}: ProjectListProps) {
  return (
    <section className="project-list-panel" data-ui-section="project-list">
      <div className="section-heading">
        <h2>项目列表</h2>
        <span className="project-count">{projects.length}</span>
      </div>

      {projects.length === 0 ? (
        <p className="empty-state">暂无小说项目。</p>
      ) : (
        <ul className="project-list">
          {projects.map((project) => (
            <li className="project-list-item" key={project.id}>
              <button
                className="project-list-button"
                data-active={project.id === activeProjectId}
                disabled={disabled}
                type="button"
                onClick={() => onOpenProject(project.id)}
              >
                <span className="project-list-name">{project.name}</span>
                <span className="project-list-meta">
                  {project.genre || "未设置类型"} · 第 {project.currentChapter} 章
                </span>
                <span className="project-list-time">{formatTime(project.updatedAt)}</span>
              </button>
              <div className="project-row-actions">
                <button
                  className="secondary-action danger-action"
                  type="button"
                  disabled={disabled}
                  onClick={() => onDeleteProject(project)}
                >
                  删除项目
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function formatTime(value: string) {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return date.toLocaleString();
}
