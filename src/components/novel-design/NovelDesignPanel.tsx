import { useEffect, useState } from "react";
import {
  generateNovelDesign,
  getNovelDesign,
  saveNovelDesign,
} from "../../services/novelDesignService";
import type { NovelDesign } from "../../types/novelDesign";
import type { Project } from "../../types/project";
import IdeaInputForm from "./IdeaInputForm";
import NovelDesignEditor from "./NovelDesignEditor";

type NovelDesignPanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function NovelDesignPanel({ project, disabled }: NovelDesignPanelProps) {
  const [idea, setIdea] = useState("");
  const [design, setDesign] = useState<NovelDesign | null>(null);
  const [rawResponse, setRawResponse] = useState("");
  const [isLoading, setIsLoading] = useState(false);
  const [isGenerating, setIsGenerating] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始小说设计。",
  });

  useEffect(() => {
    void loadDesignForProject();
  }, [project?.id]);

  async function loadDesignForProject() {
    if (!project) {
      setIdea("");
      setDesign(null);
      setRawResponse("");
      setNotice({ type: "info", message: "请选择项目后开始小说设计。" });
      return;
    }

    setIsLoading(true);
    try {
      const storedDesign = await getNovelDesign(project.id);
      setDesign(storedDesign);
      setIdea(storedDesign?.idea ?? "");
      setRawResponse("");
      setNotice({
        type: "info",
        message: storedDesign ? "已读取本地小说设计。" : "当前项目还没有小说设计，可先输入想法生成草案。",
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

  async function handleGenerate() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }

    setIsGenerating(true);
    setRawResponse("");
    try {
      const result = await generateNovelDesign({
        projectId: project.id,
        idea,
      });
      if (result.error) {
        setNotice({ type: "error", message: result.error });
        setRawResponse(result.rawResponse ?? "");
        return;
      }
      if (!result.design) {
        setNotice({ type: "error", message: "模型返回空内容。" });
        return;
      }
      setDesign(result.design);
      setIdea(result.design.idea);
      setNotice({
        type: "info",
        message: "小说设计草案已生成。确认无误后请点击保存写入本地项目文件。",
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsGenerating(false);
    }
  }

  async function handleSave() {
    if (!project || !design) {
      return;
    }

    setIsSaving(true);
    try {
      const saved = await saveNovelDesign({
        projectId: project.id,
        design,
      });
      setDesign(saved);
      setIdea(saved.idea);
      setRawResponse("");
      setNotice({
        type: "info",
        message: "小说设计已保存到 novel-design.json，并同步更新 novel-bible.md 标记区块。",
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsSaving(false);
    }
  }

  if (!project) {
    return (
      <section className="novel-design-panel" data-ui-section="novel-design-empty">
        <div className="section-heading">
          <h2>小说设计</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isLoading || isGenerating || isSaving;

  return (
    <section className="novel-design-panel" data-ui-section="novel-design-panel">
      <div className="section-heading">
        <h2>小说设计</h2>
      </div>

      <p className="section-note">
        当前只做小说基础设计向导，不生成章节、不更新记忆、不进入自动续写。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      <IdeaInputForm
        idea={idea}
        disabled={busy}
        generating={isGenerating}
        onIdeaChange={setIdea}
        onGenerate={handleGenerate}
      />

      {rawResponse ? (
        <div className="novel-design-raw-response" data-ui-section="novel-design-raw-response">
          <label className="form-label" htmlFor="novel-design-raw-response">
            模型原始返回
          </label>
          <textarea
            id="novel-design-raw-response"
            className="form-textarea"
            value={rawResponse}
            readOnly
            rows={8}
          />
        </div>
      ) : null}

      {design ? (
        <NovelDesignEditor
          design={design}
          disabled={busy}
          saving={isSaving}
          onChange={setDesign}
          onSave={handleSave}
        />
      ) : (
        <div className="empty-state novel-design-no-draft">
          暂无草案。生成成功后会在这里显示可编辑字段。
        </div>
      )}
    </section>
  );
}
