import { useEffect, useState } from "react";
import ChapterCanonPanel from "./components/chapter-canon/ChapterCanonPanel";
import ChapterReviewPanel from "./components/chapter-review/ChapterReviewPanel";
import ChapterWritingPanel from "./components/chapter-writing/ChapterWritingPanel";
import ChapterWorkbenchPanel from "./components/chapter-workbench/ChapterWorkbenchPanel";
import CreateProjectForm from "./components/CreateProjectForm";
import DataRootSettings from "./components/DataRootSettings";
import ExportPanel from "./components/export/ExportPanel";
import MemoryUpdatePanel from "./components/memory-update/MemoryUpdatePanel";
import ModelBindingPanel from "./components/ModelBindingPanel";
import NovelDesignPanel from "./components/novel-design/NovelDesignPanel";
import OutlineGenerationPanel from "./components/novel-outline/OutlineGenerationPanel";
import ProviderForm from "./components/ProviderForm";
import ProviderList from "./components/ProviderList";
import ProjectDetail from "./components/ProjectDetail";
import ProjectList from "./components/ProjectList";
import SettingGenerationPanel from "./components/novel-setting/SettingGenerationPanel";
import {
  clearModelBinding,
  listModelBindings,
  saveModelBinding,
} from "./services/modelBindingService";
import {
  createApiProvider,
  deleteApiProvider,
  listApiProviders,
  setApiProviderEnabled,
  testApiProviderChatCompletion,
  testApiProviderConnection,
  updateApiProvider,
} from "./services/providerService";
import {
  createProject,
  deleteProject,
  getDataRoot,
  listProjects,
  openProject,
  updateProject,
} from "./services/projectService";
import type { ChapterWorkflowTargetSection } from "./types/chapterWorkflow";
import type { ModelBindingModuleKey, ModelBindingView } from "./types/modelBinding";
import type { ApiProvider, ApiProviderInput } from "./types/provider";
import type { CreateProjectInput, Project, UpdateProjectInput } from "./types/project";

type Notice = {
  type: "info" | "error";
  message: string;
};

type WorkspaceSection =
  | "projects"
  | "providers"
  | "novelDesign"
  | "novelSetting"
  | "novelOutline"
  | "chapterWriting"
  | "chapterReview"
  | "chapterCanon"
  | "memoryUpdate"
  | "chapterWorkbench"
  | "export";

type WorkspaceSectionMeta = {
  id: WorkspaceSection;
  group: "基础" | "生产" | "审核" | "资产";
  label: string;
  eyebrow: string;
  description: string;
};

const WORKSPACE_SECTIONS: WorkspaceSectionMeta[] = [
  {
    id: "projects",
    group: "基础",
    label: "项目管理",
    eyebrow: "Local",
    description: "创建、打开、维护本地小说项目，并管理 activeDataRoot。",
  },
  {
    id: "providers",
    group: "基础",
    label: "API 设置",
    eyebrow: "Provider",
    description: "配置 OpenAI 兼容 Provider、连接诊断和模块默认绑定。",
  },
  {
    id: "novelDesign",
    group: "生产",
    label: "小说设计",
    eyebrow: "Concept",
    description: "从模糊想法生成小说定位草案，保存后进入设定与大纲。",
  },
  {
    id: "novelSetting",
    group: "生产",
    label: "设定生成",
    eyebrow: "Bible",
    description: "基于已保存设计生成世界观、人物、规则和长篇约束。",
  },
  {
    id: "novelOutline",
    group: "生产",
    label: "大纲生成",
    eyebrow: "Outline",
    description: "生成远粗近细的滚动蓝图，为单章创作提供方向。",
  },
  {
    id: "chapterWriting",
    group: "生产",
    label: "单章创作",
    eyebrow: "Draft",
    description: "生成并编辑 drafts/ 草稿，草稿不会自动成为正史。",
  },
  {
    id: "chapterReview",
    group: "审核",
    label: "章节质检",
    eyebrow: "Review",
    description: "读取草稿生成质检报告，只保存 review JSON，不改正文。",
  },
  {
    id: "chapterCanon",
    group: "审核",
    label: "正史入库",
    eyebrow: "Canon",
    description: "人工确认后写入 chapters/，这是正式章节的边界。",
  },
  {
    id: "memoryUpdate",
    group: "资产",
    label: "记忆账本",
    eyebrow: "Memory",
    description: "只基于正史章节更新长篇连续性资产和风格指纹。",
  },
  {
    id: "chapterWorkbench",
    group: "资产",
    label: "章节管理",
    eyebrow: "Control",
    description: "只读总览每章草稿、质检、正史、记忆和下一步建议。",
  },
  {
    id: "export",
    group: "资产",
    label: "导出",
    eyebrow: "Export",
    description: "将正史章节合集、单章正史和项目资料包导出为本地文件。",
  },
];

const SECTION_GROUPS: Array<WorkspaceSectionMeta["group"]> = ["基础", "生产", "审核", "资产"];

const WORKFLOW_STEPS: Array<{ id: WorkspaceSection; label: string; note: string }> = [
  { id: "novelDesign", label: "小说设计", note: "定位" },
  { id: "novelSetting", label: "设定生成", note: "圣经" },
  { id: "novelOutline", label: "大纲生成", note: "蓝图" },
  { id: "chapterWriting", label: "单章草稿", note: "drafts/" },
  { id: "chapterReview", label: "章节质检", note: "review" },
  { id: "chapterCanon", label: "正史入库", note: "chapters/" },
  { id: "memoryUpdate", label: "记忆账本", note: "memory/" },
];

function sectionFromHash(): WorkspaceSection {
  if (typeof window === "undefined") {
    return "projects";
  }

  const hash = window.location.hash.replace(/^#/, "");
  const matchedSection = WORKSPACE_SECTIONS.find((section) => section.id === hash);
  return matchedSection?.id ?? "projects";
}

function isPreviewRuntimeError(error: unknown) {
  const message = error instanceof Error ? error.message : String(error);
  return message.includes("reading 'invoke'") || message.includes("__TAURI__");
}

function formatUiError(error: unknown) {
  if (isPreviewRuntimeError(error)) {
    return "当前是浏览器预览环境，未连接 Tauri 本地后端；桌面端运行时会读取本地项目、Provider 和数据目录。";
  }

  const message = error instanceof Error ? error.message : String(error);
  return message;
}

export default function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [activeProject, setActiveProject] = useState<Project | undefined>();
  const [providers, setProviders] = useState<ApiProvider[]>([]);
  const [activeProvider, setActiveProvider] = useState<ApiProvider | undefined>();
  const [modelBindings, setModelBindings] = useState<ModelBindingView[]>([]);
  const [activeSection, setActiveSection] = useState<WorkspaceSection>(() => sectionFromHash());
  const [dataRoot, setDataRoot] = useState("");
  const [isBusy, setIsBusy] = useState(false);
  const [notice, setNotice] = useState<Notice>({
    type: "info",
    message: "正在读取本地项目列表...",
  });

  useEffect(() => {
    void loadInitialData();
  }, []);

  useEffect(() => {
    function handleHashChange() {
      setActiveSection(sectionFromHash());
    }

    window.addEventListener("hashchange", handleHashChange);
    return () => window.removeEventListener("hashchange", handleHashChange);
  }, []);

  async function loadInitialData() {
    await runWithNotice(async () => {
      const [root, storedProjects, storedProviders, storedBindings] = await Promise.all([
        getDataRoot(),
        listProjects(),
        listApiProviders(),
        listModelBindings(),
      ]);
      setDataRoot(root);
      setProjects(storedProjects);
      setProviders(storedProviders);
      setModelBindings(storedBindings);
      setNotice({
        type: "info",
        message: "本地配置已加载。",
      });
    });
  }

  async function handleCreateProject(input: CreateProjectInput) {
    await runWithNotice(async () => {
      const project = await createProject(input);
      const storedProjects = await listProjects();
      setProjects(storedProjects);
      setActiveProject(project);
      setNotice({ type: "info", message: "项目已创建并保存到本地。" });
    });
  }

  async function handleOpenProject(projectId: string) {
    await runWithNotice(async () => {
      const project = await openProject(projectId);
      setActiveProject(project);
      setNotice({ type: "info", message: "项目已打开。" });
    });
  }

  async function handleProjectChanged(projectId: string) {
    const [project, storedProjects] = await Promise.all([openProject(projectId), listProjects()]);
    setActiveProject(project);
    setProjects(storedProjects);
  }

  async function handleSaveProject(projectId: string, input: UpdateProjectInput) {
    await runWithNotice(async () => {
      const project = await updateProject(projectId, input);
      const storedProjects = await listProjects();
      setProjects(storedProjects);
      setActiveProject(project);
      setNotice({ type: "info", message: "项目基础信息已保存。" });
    });
  }

  async function handleDeleteProject(project: Project) {
    const confirmed = window.confirm(
      `确定要删除项目《${project.name}》吗？此操作会删除本地项目目录，无法撤销。取消后不会发生任何删除。`,
    );
    if (!confirmed) {
      return;
    }

    await runWithNotice(async () => {
      await deleteProject(project.id);
      const storedProjects = await listProjects();
      setProjects(storedProjects);
      if (activeProject?.id === project.id) {
        setActiveProject(undefined);
      }
      setNotice({ type: "info", message: "项目已删除。" });
    }, "项目删除失败");
  }

  async function handleDataRootChanged(activeDataRoot: string) {
    const [storedProjects, storedProviders, storedBindings] = await Promise.all([
      listProjects(),
      listApiProviders(),
      listModelBindings(),
    ]);
    setDataRoot(activeDataRoot);
    setProjects(storedProjects);
    setProviders(storedProviders);
    setModelBindings(storedBindings);
    setActiveProject(undefined);
    setActiveProvider(undefined);
    setNotice({
      type: "info",
      message: "数据目录已切换，建议重启应用以确保所有模块使用新目录。",
    });
  }

  async function handleSaveProvider(providerId: string | undefined, input: ApiProviderInput) {
    await runWithNotice(async () => {
      const result = providerId
        ? await updateApiProvider(providerId, input)
        : await createApiProvider(input);
      const storedProviders = await listApiProviders();
      setProviders(storedProviders);
      setActiveProvider(result.provider);
      setNotice({
        type: result.warning ? "error" : "info",
        message: result.warning ?? "Provider 已保存。",
      });
    });
  }

  async function handleToggleProvider(provider: ApiProvider) {
    await runWithNotice(async () => {
      const updated = await setApiProviderEnabled(provider.id, !provider.enabled);
      const storedProviders = await listApiProviders();
      const storedBindings = await listModelBindings();
      setProviders(storedProviders);
      setModelBindings(storedBindings);
      setActiveProvider(updated);
      setNotice({ type: "info", message: updated.enabled ? "Provider 已启用。" : "Provider 已禁用。" });
    });
  }

  async function handleDeleteProvider(provider: ApiProvider) {
    const confirmed = window.confirm(
      `确定要删除 Provider「${provider.name}」吗？此操作会移除该 Provider 配置，并同步删除系统凭据中的 API Key；不会删除项目文件、小说正文或记忆账本。取消后不会发生任何删除。`,
    );
    if (!confirmed) {
      return;
    }

    await runWithNotice(async () => {
      await deleteApiProvider(provider.id);
      const storedProviders = await listApiProviders();
      const storedBindings = await listModelBindings();
      setProviders(storedProviders);
      setModelBindings(storedBindings);
      if (activeProvider?.id === provider.id) {
        setActiveProvider(undefined);
      }
      setNotice({ type: "info", message: "Provider 已删除，系统凭据中的 API Key 已同步删除。" });
    });
  }

  async function handleTestProvider(provider: ApiProvider) {
    await runWithNotice(async () => {
      const result = await testApiProviderConnection(provider.id);
      const storedProviders = await listApiProviders();
      const storedBindings = await listModelBindings();
      setProviders(storedProviders);
      setModelBindings(storedBindings);
      setActiveProvider(result.provider);
      setNotice({
        type: result.available && !result.warning ? "info" : "error",
        message: result.warning ?? result.message,
      });
    });
  }

  async function handleDiagnoseProviderChat(provider: ApiProvider) {
    await runWithNotice(async () => {
      const result = await testApiProviderChatCompletion(provider.id);
      setNotice({
        type: result.available ? "info" : "error",
        message: result.message,
      });
    });
  }

  async function handleSaveModelBinding(moduleKey: ModelBindingModuleKey, providerId: string) {
    await runWithNotice(async () => {
      await saveModelBinding(moduleKey, providerId);
      const storedBindings = await listModelBindings();
      setModelBindings(storedBindings);
      setNotice({ type: "info", message: "模块模型绑定已保存。" });
    });
  }

  async function handleClearModelBinding(moduleKey: ModelBindingModuleKey) {
    await runWithNotice(async () => {
      await clearModelBinding(moduleKey);
      const storedBindings = await listModelBindings();
      setModelBindings(storedBindings);
      setNotice({ type: "info", message: "模块模型绑定已清空。" });
    });
  }

  function handleChapterWorkflowNavigate(section: ChapterWorkflowTargetSection) {
    activateSection(section);
  }

  function activateSection(section: WorkspaceSection) {
    setActiveSection(section);
    const nextHash = `#${section}`;
    if (window.location.hash !== nextHash) {
      window.history.replaceState(null, "", nextHash);
    }
  }

  async function runWithNotice(action: () => Promise<void>, errorPrefix?: string) {
    setIsBusy(true);
    try {
      await action();
    } catch (error) {
      const message = formatUiError(error);
      setNotice({
        type: isPreviewRuntimeError(error) ? "info" : "error",
        message: errorPrefix ? `${errorPrefix}：${message}` : message,
      });
    } finally {
      setIsBusy(false);
    }
  }

  const activeMeta =
    WORKSPACE_SECTIONS.find((section) => section.id === activeSection) ?? WORKSPACE_SECTIONS[0];
  const activeProjectName = activeProject?.name ?? "未打开项目";

  return (
    <main className="app-shell" data-ui-page="local-workbench">
      <div className="paper-grain" aria-hidden="true" />

      <header className="app-header">
        <div className="brand-cluster">
          <div className="brand-mark" aria-hidden="true">
            <span className="brand-glyph">云</span>
            <span className="brand-wave brand-wave-a" />
            <span className="brand-wave brand-wave-b" />
          </div>
          <div className="brand-copy">
            <p className="brand-kicker">Yunyin Novel Factory</p>
            <h1>云音小说工厂</h1>
            <p>本地 AI 长篇小说生产工作台</p>
          </div>
        </div>

        <div className="header-status-grid">
          <div className="header-status-card">
            <span>当前项目</span>
            <strong>{activeProjectName}</strong>
            <small>{activeProject ? `已推进到第 ${activeProject.currentChapter} 章` : "先在项目管理中打开项目"}</small>
          </div>
          <div className="data-root header-status-card" data-ui-section="data-root">
            <span>本地数据目录</span>
            <strong title={dataRoot}>{dataRoot || "读取中..."}</strong>
            <small>activeDataRoot</small>
          </div>
        </div>
      </header>

      <section className="command-deck" aria-label="当前工作区">
        <div className="command-copy">
          <span className="section-group-badge">{activeMeta.group}</span>
          <p>{activeMeta.eyebrow}</p>
          <h2>{activeMeta.label}</h2>
          <span>{activeMeta.description}</span>
        </div>
        <div className="status-line" data-status={notice.type} role={notice.type === "error" ? "alert" : "status"}>
          <span className="status-dot" aria-hidden="true" />
          {notice.message}
        </div>
        <div className="workflow-ribbon" aria-label="小说生产流程">
          {WORKFLOW_STEPS.map((step, index) => (
            <button
              key={step.id}
              className="workflow-ribbon-step"
              data-active={activeSection === step.id}
              type="button"
              onClick={() => activateSection(step.id)}
            >
              <span>{String(index + 1).padStart(2, "0")}</span>
              <strong>{step.label}</strong>
              <small>{step.note}</small>
            </button>
          ))}
        </div>
      </section>

      <nav className="section-switcher" data-ui-section="workspace-switcher" aria-label="工作区导航">
        {SECTION_GROUPS.map((group) => (
          <section className="section-switcher-group" key={group}>
            <span>{group}</span>
            <div>
              {WORKSPACE_SECTIONS.filter((section) => section.group === group).map((section) => (
                <button
                  className="section-tab"
                  data-active={activeSection === section.id}
                  type="button"
                  key={section.id}
                  onClick={() => activateSection(section.id)}
                >
                  <small>{section.eyebrow}</small>
                  {section.label}
                </button>
              ))}
            </div>
          </section>
        ))}
      </nav>

      {activeSection === "projects" ? (
        <div className="workspace-layout" data-ui-section="project-manager">
          <aside className="workspace-sidebar">
            <ProjectList
              projects={projects}
              activeProjectId={activeProject?.id}
              disabled={isBusy}
              onOpenProject={handleOpenProject}
              onDeleteProject={handleDeleteProject}
            />
          </aside>

          <section className="workspace-main">
            <DataRootSettings
              currentDataRoot={dataRoot}
              disabled={isBusy}
              onDataRootChanged={handleDataRootChanged}
            />
            <CreateProjectForm disabled={isBusy} onSubmit={handleCreateProject} />
            <ProjectDetail
              project={activeProject}
              disabled={isBusy}
              onSaveProject={handleSaveProject}
              onDeleteProject={handleDeleteProject}
            />
          </section>
        </div>
      ) : activeSection === "providers" ? (
        <div className="workspace-layout" data-ui-section="provider-settings">
          <aside className="workspace-sidebar">
            <ProviderList
              providers={providers}
              activeProviderId={activeProvider?.id}
              disabled={isBusy}
              onSelectProvider={setActiveProvider}
              onToggleProvider={handleToggleProvider}
              onDeleteProvider={handleDeleteProvider}
              onTestProvider={handleTestProvider}
              onDiagnoseChatProvider={handleDiagnoseProviderChat}
            />
          </aside>

          <section className="workspace-main">
            <ProviderForm
              provider={activeProvider}
              disabled={isBusy}
              onSubmit={handleSaveProvider}
              onNewProvider={() => setActiveProvider(undefined)}
            />
            <ModelBindingPanel
              bindings={modelBindings}
              providers={providers}
              disabled={isBusy}
              onSaveBinding={handleSaveModelBinding}
              onClearBinding={handleClearModelBinding}
            />
          </section>
        </div>
      ) : activeSection === "novelDesign" ? (
        <div className="workspace-single-column" data-ui-section="novel-design-workspace">
          <NovelDesignPanel project={activeProject} disabled={isBusy} />
        </div>
      ) : activeSection === "novelSetting" ? (
        <div className="workspace-single-column" data-ui-section="setting-generation-workspace">
          <SettingGenerationPanel project={activeProject} disabled={isBusy} />
        </div>
      ) : activeSection === "novelOutline" ? (
        <div className="workspace-single-column" data-ui-section="outline-generation-workspace">
          <OutlineGenerationPanel project={activeProject} disabled={isBusy} />
        </div>
      ) : activeSection === "chapterWriting" ? (
        <div className="workspace-single-column" data-ui-section="chapter-writing-workspace">
          <ChapterWritingPanel project={activeProject} disabled={isBusy} />
        </div>
      ) : activeSection === "chapterReview" ? (
        <div className="workspace-single-column" data-ui-section="chapter-review-workspace">
          <ChapterReviewPanel project={activeProject} disabled={isBusy} />
        </div>
      ) : activeSection === "chapterCanon" ? (
        <div className="workspace-single-column" data-ui-section="chapter-canon-workspace">
          <ChapterCanonPanel
            project={activeProject}
            disabled={isBusy}
            onProjectChanged={handleProjectChanged}
          />
        </div>
      ) : activeSection === "memoryUpdate" ? (
        <div className="workspace-single-column" data-ui-section="memory-update-workspace">
          <MemoryUpdatePanel project={activeProject} disabled={isBusy} />
        </div>
      ) : activeSection === "chapterWorkbench" ? (
        <div className="workspace-single-column" data-ui-section="chapter-workbench-workspace">
          <ChapterWorkbenchPanel
            project={activeProject}
            disabled={isBusy}
            onNavigate={handleChapterWorkflowNavigate}
          />
        </div>
      ) : (
        <div className="workspace-single-column" data-ui-section="export-workspace">
          <ExportPanel project={activeProject} disabled={isBusy} />
        </div>
      )}
    </main>
  );
}
