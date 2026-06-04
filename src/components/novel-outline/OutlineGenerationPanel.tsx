import { useEffect, useState } from "react";
import { getNovelDesign } from "../../services/novelDesignService";
import {
  generateNovelOutline,
  getNovelOutline,
  saveNovelOutline,
} from "../../services/novelOutlineService";
import { getNovelSetting } from "../../services/novelSettingService";
import type { NovelOutline, OutlineGenerationMode } from "../../types/novelOutline";
import type { Project } from "../../types/project";
import NovelOutlineEditor from "./NovelOutlineEditor";
import OutlineRequirementForm from "./OutlineRequirementForm";

type OutlineGenerationPanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function OutlineGenerationPanel({
  project,
  disabled,
}: OutlineGenerationPanelProps) {
  const [requirement, setRequirement] = useState("");
  const [outline, setOutline] = useState<NovelOutline | null>(null);
  const [generationMode, setGenerationMode] = useState<OutlineGenerationMode>("standard");
  const [rawResponse, setRawResponse] = useState("");
  const [hasSavedDesign, setHasSavedDesign] = useState(false);
  const [hasSavedSetting, setHasSavedSetting] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isGenerating, setIsGenerating] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始大纲生成。",
  });

  useEffect(() => {
    void loadOutlineForProject();
  }, [project?.id]);

  async function loadOutlineForProject() {
    if (!project) {
      setRequirement("");
      setOutline(null);
      setRawResponse("");
      setHasSavedDesign(false);
      setHasSavedSetting(false);
      setNotice({ type: "info", message: "请选择项目后开始大纲生成。" });
      return;
    }

    setIsLoading(true);
    try {
      const [storedDesign, storedSetting, storedOutline] = await Promise.all([
        getNovelDesign(project.id),
        getNovelSetting(project.id),
        getNovelOutline(project.id),
      ]);
      const designExists = Boolean(storedDesign);
      const settingExists = Boolean(storedSetting);
      setHasSavedDesign(designExists);
      setHasSavedSetting(settingExists);
      setOutline(storedOutline);
      setRawResponse("");
      setNotice({
        type: designExists && settingExists ? "info" : "error",
        message: !designExists
          ? "请先在“小说设计”中生成并保存 novel-design.json。"
          : !settingExists
            ? "请先在“设定生成”中生成并保存 novel-setting.json。"
            : storedOutline
              ? "已读取本地大纲蓝图。"
              : "已检测到小说设计和项目设定，可以生成大纲蓝图草案。",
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
    if (!hasSavedDesign) {
      setNotice({ type: "error", message: "请先在“小说设计”中生成并保存 novel-design.json。" });
      return;
    }
    if (!hasSavedSetting) {
      setNotice({ type: "error", message: "请先在“设定生成”中生成并保存 novel-setting.json。" });
      return;
    }

    setIsGenerating(true);
    setRawResponse("");
    setNotice({
      type: "info",
      message: "正在生成大纲草案，请稍候……",
    });
    try {
      const result = await generateNovelOutline({
        projectId: project.id,
        requirement,
        generationMode,
      });
      if (result.error) {
        setNotice({ type: "error", message: result.error });
        setRawResponse(result.rawResponse ?? "");
        return;
      }
      if (!result.outline) {
        setNotice({ type: "error", message: "模型返回空内容。" });
        return;
      }
      setOutline(result.outline);
      setNotice({
        type: "info",
        message: "大纲蓝图草案已生成。确认无误后请点击保存写入本地项目文件。",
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
    if (!project || !outline) {
      return;
    }

    setIsSaving(true);
    try {
      const saved = await saveNovelOutline({
        projectId: project.id,
        outline,
      });
      setOutline(saved);
      setRawResponse("");
      setNotice({
        type: "info",
        message:
          "大纲蓝图已保存到 novel-outline.json，并同步更新 novel-bible.md 的 OUTLINE 标记区块。",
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
      <section className="outline-generation-panel" data-ui-section="outline-generation-empty">
        <div className="section-heading">
          <h2>大纲生成</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isLoading || isGenerating || isSaving;

  return (
    <section className="outline-generation-panel" data-ui-section="outline-generation-panel">
      <div className="section-heading">
        <h2>大纲生成</h2>
      </div>

      <p className="section-note">
        当前只做“滚动蓝图基础版”：全书主线粗纲、分卷/阶段结构、前 30 章中纲、未来 5 章细纲和下一章方向提示。不生成单章正文、场景卡、质检或记忆更新。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      {isGenerating ? (
        <div className="local-status-line" data-status="info">
          正在调用模型生成大纲蓝图，耗时可能较长，请等待。
        </div>
      ) : null}

      <div className="outline-generation-diagnostics" data-ui-section="outline-generation-mode">
        <div className="form-row">
          <label className="form-label" htmlFor="outline-generation-mode">
            生成模式
          </label>
          <select
            id="outline-generation-mode"
            className="form-input"
            value={generationMode}
            onChange={(event) => setGenerationMode(event.target.value as OutlineGenerationMode)}
            disabled={busy}
          >
            <option value="standard">标准模式</option>
            <option value="conservative">保守兼容模式</option>
          </select>
          <p className="form-help">
            标准模式使用 Provider 的 temperature、top_p 和输出 token 参数模式；保守兼容模式不发送这些参数，并使用更短提示词，优先保证生成成功。
          </p>
        </div>
      </div>

      <OutlineRequirementForm
        requirement={requirement}
        disabled={busy}
        generating={isGenerating}
        hasSavedDesign={hasSavedDesign}
        hasSavedSetting={hasSavedSetting}
        onRequirementChange={setRequirement}
        onGenerate={handleGenerate}
      />

      {rawResponse ? (
        <div className="outline-generation-raw-response" data-ui-section="outline-generation-raw-response">
          <label className="form-label" htmlFor="outline-generation-raw-response">
            模型原始返回
          </label>
          <textarea
            id="outline-generation-raw-response"
            className="form-textarea"
            value={rawResponse}
            readOnly
            rows={8}
          />
        </div>
      ) : null}

      {outline ? (
        <NovelOutlineEditor
          outline={outline}
          disabled={busy}
          saving={isSaving}
          onChange={setOutline}
          onSave={handleSave}
        />
      ) : (
        <div className="empty-state outline-generation-no-draft">
          暂无大纲草案。生成成功后会在这里显示可编辑字段。
        </div>
      )}
    </section>
  );
}
