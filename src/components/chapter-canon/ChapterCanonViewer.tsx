import type { CanonChapter } from "../../types/chapterCanon";

type ChapterCanonViewerProps = {
  canonChapter: CanonChapter | null;
};

export default function ChapterCanonViewer({ canonChapter }: ChapterCanonViewerProps) {
  if (!canonChapter) {
    return (
      <div className="empty-state chapter-canon-no-content">
        暂无已入库章节。读取预览或完成入库后，会在这里显示正式章节内容。
      </div>
    );
  }

  return (
    <section className="chapter-canon-viewer" data-ui-section="chapter-canon-viewer">
      <div className="section-heading">
        <h2>已入库章节</h2>
      </div>

      <dl className="chapter-canon-meta">
        <div>
          <dt>章节号</dt>
          <dd>{canonChapter.chapterNumber}</dd>
        </div>
        <div>
          <dt>章节标题</dt>
          <dd>{canonChapter.title || "未填写"}</dd>
        </div>
        <div>
          <dt>状态</dt>
          <dd>{canonChapter.status}</dd>
        </div>
        <div>
          <dt>正史文件</dt>
          <dd>{canonChapter.contentFile}</dd>
        </div>
        <div>
          <dt>来源草稿</dt>
          <dd>{canonChapter.sourceDraftFile}</dd>
        </div>
        <div>
          <dt>来源质检</dt>
          <dd>{canonChapter.sourceReviewFile}</dd>
        </div>
        <div>
          <dt>字数估算</dt>
          <dd>{canonChapter.wordCount}</dd>
        </div>
        <div>
          <dt>入库时间</dt>
          <dd>{canonChapter.importedAt || "未记录"}</dd>
        </div>
      </dl>

      <textarea
        className="form-textarea chapter-canon-content"
        value={canonChapter.content}
        readOnly
        rows={18}
      />
    </section>
  );
}
