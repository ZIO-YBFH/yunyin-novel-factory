import { useEffect, useState } from "react";
import { getChapterWorkflowStatus } from "../../services/chapterWorkflowService";
import type {
  ChapterWorkflowOverview,
  ChapterWorkflowTargetSection,
} from "../../types/chapterWorkflow";
import type { Project } from "../../types/project";
import ChapterWorkflowTable from "./ChapterWorkflowTable";

type ChapterWorkbenchPanelProps = {
  project?: Project;
  disabled: boolean;
  onNavigate: (section: ChapterWorkflowTargetSection) => void;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function ChapterWorkbenchPanel({
  project,
  disabled,
  onNavigate,
}: ChapterWorkbenchPanelProps) {
  const [overview, setOverview] = useState<ChapterWorkflowOverview | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后查看章节流程状态。",
  });

  useEffect(() => {
    setOverview(null);
    setNotice({
      type: project ? "info" : "error",
      message: project
        ? "章节管理只读取 drafts/、chapters/ 和 memory/ 状态，不会修改任何项目文件。"
        : "请先在项目管理中打开一个小说项目。",
    });
    if (project) {
      void loadStatus(project.id);
    }
  }, [project?.id]);

  async function loadStatus(projectId = project?.id) {
    if (!projectId) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }

    setIsLoading(true);
    try {
      const nextOverview = await getChapterWorkflowStatus(projectId);
      setOverview(nextOverview);
      setNotice({
        type: nextOverview.warnings.length > 0 ? "error" : "info",
        message:
          nextOverview.warnings.length > 0
            ? "章节状态已读取，但存在目录或 memory 文件异常，请查看页面提示。"
            : "章节状态已读取。",
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsLoading(false);
    }
  }

  if (!project) {
    return (
      <section className="chapter-workbench-panel" data-ui-section="chapter-workbench-empty">
        <div className="section-heading">
          <h2>章节管理</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isLoading;

  return (
    <section className="chapter-workbench-panel" data-ui-section="chapter-workbench-panel">
      <div className="section-heading">
        <h2>章节管理</h2>
      </div>

      <p className="section-note">
        章节管理是流程总览，不会触发生成、质检、入库或记忆更新。这里仅按当前 activeDataRoot
        读取项目相对路径下的文件状态。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      <section className="chapter-workbench-summary" data-ui-section="chapter-workbench-summary">
        <dl className="chapter-workbench-meta">
          <div>
            <dt>当前项目</dt>
            <dd>{project.name}</dd>
          </div>
          <div>
            <dt>project.currentChapter</dt>
            <dd>{overview?.currentChapter ?? project.currentChapter}</dd>
          </div>
          <div>
            <dt>章节数量</dt>
            <dd>{overview?.chapters.length ?? 0}</dd>
          </div>
        </dl>

        <div className="chapter-workbench-actions">
          <button
            className="secondary-action"
            type="button"
            disabled={busy}
            onClick={() => loadStatus()}
          >
            {isLoading ? "刷新中..." : "刷新章节状态"}
          </button>
        </div>
      </section>

      {overview?.warnings.length ? (
        <section className="chapter-workbench-warning-list" data-ui-section="chapter-workbench-warnings">
          <h3>全局提示</h3>
          <ul>
            {overview.warnings.map((warning) => (
              <li key={warning}>{warning}</li>
            ))}
          </ul>
        </section>
      ) : null}

      {overview ? (
        <ChapterWorkflowTable
          chapters={overview.chapters}
          disabled={busy}
          onNavigate={onNavigate}
        />
      ) : (
        <p className="empty-state">
          {isLoading ? "正在读取章节状态..." : "暂无章节状态，请点击刷新章节状态。"}
        </p>
      )}
    </section>
  );
}
