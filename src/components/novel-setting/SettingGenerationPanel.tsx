import { useEffect, useState } from "react";
import { getNovelDesign } from "../../services/novelDesignService";
import {
  diagnoseNovelSettingMinimalGeneration,
  generateNovelSetting,
  getNovelSetting,
  saveNovelSetting,
} from "../../services/novelSettingService";
import type { NovelSetting, SettingGenerationMode } from "../../types/novelSetting";
import type { Project } from "../../types/project";
import NovelSettingEditor from "./NovelSettingEditor";
import SettingRequirementForm from "./SettingRequirementForm";

type SettingGenerationPanelProps = {
  project?: Project;
  disabled: boolean;
};

type LocalNotice = {
  type: "info" | "error";
  message: string;
};

export default function SettingGenerationPanel({
  project,
  disabled,
}: SettingGenerationPanelProps) {
  const [requirement, setRequirement] = useState("");
  const [setting, setSetting] = useState<NovelSetting | null>(null);
  const [generationMode, setGenerationMode] = useState<SettingGenerationMode>("standard");
  const [rawResponse, setRawResponse] = useState("");
  const [hasSavedDesign, setHasSavedDesign] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [isGenerating, setIsGenerating] = useState(false);
  const [isDiagnosing, setIsDiagnosing] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [notice, setNotice] = useState<LocalNotice>({
    type: "info",
    message: "请选择项目后开始设定生成。",
  });

  useEffect(() => {
    void loadSettingForProject();
  }, [project?.id]);

  async function loadSettingForProject() {
    if (!project) {
      setRequirement("");
      setSetting(null);
      setRawResponse("");
      setHasSavedDesign(false);
      setNotice({ type: "info", message: "请选择项目后开始设定生成。" });
      return;
    }

    setIsLoading(true);
    try {
      const [storedDesign, storedSetting] = await Promise.all([
        getNovelDesign(project.id),
        getNovelSetting(project.id),
      ]);
      const designExists = Boolean(storedDesign);
      setHasSavedDesign(designExists);
      setSetting(storedSetting);
      setRawResponse("");
      setNotice({
        type: designExists ? "info" : "error",
        message: designExists
          ? storedSetting
            ? "已读取本地项目设定。"
            : "已检测到小说设计，可以生成项目设定草案。"
          : "请先在“小说设计”中生成并保存 novel-design.json。",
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

    setIsGenerating(true);
    setRawResponse("");
    setNotice({
      type: "info",
      message: "正在生成设定草案，请稍候……",
    });
    try {
      const result = await generateNovelSetting({
        projectId: project.id,
        requirement,
        generationMode,
      });
      if (result.error) {
        setNotice({ type: "error", message: result.error });
        setRawResponse(result.rawResponse ?? "");
        return;
      }
      if (!result.setting) {
        setNotice({ type: "error", message: "模型返回空内容。" });
        return;
      }
      setSetting(result.setting);
      setNotice({
        type: "info",
        message: "项目设定草案已生成。确认无误后请点击保存写入本地项目文件。",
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

  async function handleDiagnoseMinimalChat() {
    if (!project) {
      setNotice({ type: "error", message: "请先打开项目。" });
      return;
    }

    setIsDiagnosing(true);
    setRawResponse("");
    setNotice({ type: "info", message: "正在执行极简聊天诊断，请稍候……" });
    try {
      const result = await diagnoseNovelSettingMinimalGeneration(project.id);
      setNotice({
        type: result.available ? "info" : "error",
        message: result.message,
      });
    } catch (error) {
      setNotice({
        type: "error",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setIsDiagnosing(false);
    }
  }

  async function handleSave() {
    if (!project || !setting) {
      return;
    }

    setIsSaving(true);
    try {
      const saved = await saveNovelSetting({
        projectId: project.id,
        setting,
      });
      setSetting(saved);
      setRawResponse("");
      setNotice({
        type: "info",
        message: "项目设定已保存到 novel-setting.json，并同步更新 novel-bible.md 的设定标记区块。",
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
      <section className="setting-generation-panel" data-ui-section="setting-generation-empty">
        <div className="section-heading">
          <h2>设定生成</h2>
        </div>
        <p className="empty-state">请先在项目管理中打开一个小说项目。</p>
      </section>
    );
  }

  const busy = disabled || isLoading || isGenerating || isDiagnosing || isSaving;
  const showTimeoutHelp =
    notice.type === "error" && (notice.message.includes("超时") || notice.message.includes("timeout"));

  return (
    <section className="setting-generation-panel" data-ui-section="setting-generation-panel">
      <div className="section-heading">
        <h2>设定生成</h2>
      </div>

      <p className="section-note">
        当前只做项目圣经扩展设定，不生成章节正文、场景卡、大纲、质检或记忆更新。
      </p>

      <p className="section-note">
        设定生成属于真实模型调用，可能需要 30-180 秒。若频繁超时，请在 API 设置中提高 timeout 秒数。
      </p>

      <div className="local-status-line" data-status={notice.type}>
        {notice.message}
      </div>

      {isGenerating ? (
        <div className="local-status-line" data-status="info">
          正在调用模型生成设定，耗时可能较长，请等待。
        </div>
      ) : null}

      {isDiagnosing ? (
        <div className="local-status-line" data-status="info">
          正在用最小请求体测试 chat/completions，请等待。
        </div>
      ) : null}

      {showTimeoutHelp ? (
        <p className="section-note setting-generation-timeout-help">
          可前往 API 设置，将该 Provider 的 timeout 秒数调高到 120-180 后重试。
        </p>
      ) : null}

      <div className="setting-generation-diagnostics" data-ui-section="setting-generation-diagnostics">
        <div className="form-row">
          <label className="form-label" htmlFor="setting-generation-mode">
            生成模式
          </label>
          <select
            id="setting-generation-mode"
            className="form-input"
            value={generationMode}
            onChange={(event) => setGenerationMode(event.target.value as SettingGenerationMode)}
            disabled={busy}
          >
            <option value="standard">标准模式</option>
            <option value="conservative">保守兼容模式</option>
          </select>
          <p className="form-help">
            保守兼容模式不发送 temperature、top_p 和输出 token 参数，并使用更短提示词，优先保证生成可用。
          </p>
        </div>

        <button
          className="secondary-action"
          type="button"
          disabled={busy}
          onClick={handleDiagnoseMinimalChat}
        >
          {isDiagnosing ? "诊断中……" : "极简聊天诊断"}
        </button>
        <p className="section-note">
          极简聊天诊断只发送 model、messages: ping 和 stream: false，不读取小说设计或设定文件，也不会写入项目文件。
        </p>
      </div>

      <SettingRequirementForm
        requirement={requirement}
        disabled={busy}
        generating={isGenerating}
        hasSavedDesign={hasSavedDesign}
        onRequirementChange={setRequirement}
        onGenerate={handleGenerate}
      />

      {rawResponse ? (
        <div className="setting-generation-raw-response" data-ui-section="setting-generation-raw-response">
          <label className="form-label" htmlFor="setting-generation-raw-response">
            模型原始返回
          </label>
          <textarea
            id="setting-generation-raw-response"
            className="form-textarea"
            value={rawResponse}
            readOnly
            rows={8}
          />
        </div>
      ) : null}

      {setting ? (
        <NovelSettingEditor
          setting={setting}
          disabled={busy}
          saving={isSaving}
          onChange={setSetting}
          onSave={handleSave}
        />
      ) : (
        <div className="empty-state setting-generation-no-draft">
          暂无设定草案。生成成功后会在这里显示可编辑字段。
        </div>
      )}
    </section>
  );
}
