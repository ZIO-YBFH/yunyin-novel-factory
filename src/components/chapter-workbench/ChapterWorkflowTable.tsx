import type {
  ChapterWorkflowStage,
  ChapterWorkflowStatus,
  ChapterWorkflowTargetSection,
} from "../../types/chapterWorkflow";

type ChapterWorkflowTableProps = {
  chapters: ChapterWorkflowStatus[];
  disabled: boolean;
  onNavigate: (section: ChapterWorkflowTargetSection) => void;
};

export default function ChapterWorkflowTable({
  chapters,
  disabled,
  onNavigate,
}: ChapterWorkflowTableProps) {
  if (chapters.length === 0) {
    return <p className="empty-state">暂无章节状态。</p>;
  }

  return (
    <div className="chapter-workflow-table-wrapper" data-ui-section="chapter-workflow-table">
      <table className="chapter-workflow-table">
        <thead>
          <tr>
            <th>章节</th>
            <th>标题</th>
            <th>流程状态</th>
            <th>文件状态</th>
            <th>字数</th>
            <th>更新时间</th>
            <th>下一步</th>
          </tr>
        </thead>
        <tbody>
          {chapters.map((chapter) => (
            <tr key={chapter.chapterNumber} data-workflow-stage={chapter.workflowStage}>
              <td>第 {chapter.chapterNumber} 章</td>
              <td>{chapter.title}</td>
              <td>
                <span className="workflow-stage-badge" data-stage={chapter.workflowStage}>
                  {stageLabel(chapter.workflowStage)}
                </span>
              </td>
              <td>
                <FileStatusList chapter={chapter} />
              </td>
              <td>{chapter.wordCount}</td>
              <td>{formatTime(chapter.updatedAt)}</td>
              <td>
                <div className="chapter-workflow-next-action">
                  <span>{chapter.nextRecommendedAction}</span>
                  {actionTarget(chapter.workflowStage) ? (
                    <button
                      className="secondary-action"
                      type="button"
                      disabled={disabled}
                      onClick={() => onNavigate(actionTarget(chapter.workflowStage)!)}
                    >
                      {actionLabel(chapter.workflowStage)}
                    </button>
                  ) : null}
                  {chapter.warnings.length > 0 ? (
                    <ul className="chapter-workflow-warnings">
                      {chapter.warnings.map((warning) => (
                        <li key={warning}>{warning}</li>
                      ))}
                    </ul>
                  ) : null}
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function FileStatusList({ chapter }: { chapter: ChapterWorkflowStatus }) {
  return (
    <dl className="chapter-workflow-file-list">
      <FileStatus label="草稿正文" exists={chapter.draftExists} file={chapter.draftFile} />
      <FileStatus label="草稿元信息" exists={chapter.draftMetaExists} file={chapter.draftMetaFile} />
      <FileStatus label="质检报告" exists={chapter.reviewExists} file={chapter.reviewFile} />
      <FileStatus label="正史正文" exists={chapter.canonExists} file={chapter.canonFile} />
      <FileStatus label="正史元信息" exists={chapter.canonMetaExists} file={chapter.canonMetaFile} />
      <FileStatus label="记忆更新" exists={chapter.memoryUpdated} file={null} />
    </dl>
  );
}

function FileStatus({
  label,
  exists,
  file,
}: {
  label: string;
  exists: boolean;
  file: string | null;
}) {
  return (
    <div className="chapter-workflow-file-status" data-exists={exists}>
      <dt>{label}</dt>
      <dd>
        <span className="file-state-dot" aria-hidden="true" />
        {exists ? file ?? "已更新" : "未生成"}
      </dd>
    </div>
  );
}

function stageLabel(stage: ChapterWorkflowStage) {
  switch (stage) {
    case "memoryUpdated":
      return "已更新记忆";
    case "canon":
      return "已入库";
    case "reviewed":
      return "已质检";
    case "draft":
      return "有草稿";
    case "notStarted":
      return "未开始";
    default:
      return stage;
  }
}

function actionTarget(stage: ChapterWorkflowStage): ChapterWorkflowTargetSection | null {
  switch (stage) {
    case "notStarted":
      return "chapterWriting";
    case "draft":
      return "chapterReview";
    case "reviewed":
      return "chapterCanon";
    case "canon":
      return "memoryUpdate";
    case "memoryUpdated":
      return null;
    default:
      return null;
  }
}

function actionLabel(stage: ChapterWorkflowStage) {
  switch (stage) {
    case "notStarted":
      return "去单章创作";
    case "draft":
      return "去章节质检";
    case "reviewed":
      return "去正史入库";
    case "canon":
      return "去记忆账本";
    default:
      return "";
  }
}

function formatTime(value: string | null) {
  if (!value) {
    return "无";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return date.toLocaleString();
}
