# UI Handoff

本文档用于交接“云音小说工厂”的低保真界面骨架。当前 UI 已覆盖项目管理、API Provider 配置、模块模型绑定、小说设计向导、设定生成、大纲生成、单章创作草稿、章节质检、正史入库、记忆账本和章节管理 / 创作工作台功能，不代表最终视觉方案；最终 UI 视觉设计交给专业 UI 团队。

## UI v0.1 状态

UI v0.1 已接入并完成桌面端回归验收，当前 UI 统一改造已完成并冻结为后续功能开发的界面基线。任务 12 导出区已完成基础功能骨架并通过人工 GUI 验收；导出区仍遵循 UI v0.1 的低保真边界，后续视觉优化交给 UI 团队。

## 1. 当前页面结构

当前只有一个页面：本地工作台。页面内用低保真区域切换分为“项目管理”、“API 设置”、“小说设计”、“设定生成”、“大纲生成”、“单章创作”、“章节质检”、“正史入库”、“记忆账本”、“章节管理”和“导出”。API 设置区已通过任务 2 人工 GUI 验收，模块绑定区已通过任务 3 人工 GUI 验收；小说设计区已通过任务 4 人工 GUI 验收；设定生成区已通过任务 5 人工 GUI 验收；大纲生成区已通过任务 6 人工 GUI 验收；单章创作区已通过任务 7 人工 GUI 验收；章节质检区已通过任务 8 人工 GUI 验收；正史入库区已通过任务 9 人工 GUI 验收；记忆账本区已通过任务 10 人工 GUI 验收；章节管理区已通过任务 11 人工 GUI 验收；导出区已通过任务 12 人工 GUI 验收；项目删除功能作为任务 1.1 基础补丁已通过人工 GUI 验收；自定义数据目录作为任务 1.2 基础补丁已通过人工 GUI 验收。所有区域都仍是低保真功能骨架，最终视觉方案交给专业 UI 团队。

```text
App
  Header: 应用名 + 本地数据目录
  StatusLine: 当前操作状态或错误提示
  SectionSwitcher: 项目管理 / API 设置 / 小说设计 / 设定生成
  ProjectManager
    Sidebar: 项目列表 + 删除项目
    Main: 创建项目 + 项目基础信息 + 删除当前项目
  ProviderSettings
    Sidebar: Provider 列表
    Main: Provider 表单 + 模块模型绑定
  NovelDesign
    Main: 初始想法输入 + 草案编辑 + 原始返回临时展示 + 保存
  SettingGeneration
    Main: 生成模式 + 极简聊天诊断 + 补充设定要求 + 设定草案编辑 + 原始返回临时展示 + 保存
```

## 2. 组件树

```text
src/App.tsx
  src/components/ProjectList.tsx
  src/components/CreateProjectForm.tsx
  src/components/ProjectDetail.tsx
  src/components/ProviderList.tsx
  src/components/ProviderForm.tsx
  src/components/ModelBindingPanel.tsx
  src/components/novel-design/NovelDesignPanel.tsx
    src/components/novel-design/IdeaInputForm.tsx
    src/components/novel-design/NovelDesignEditor.tsx
  src/components/novel-setting/SettingGenerationPanel.tsx
    src/components/novel-setting/SettingRequirementForm.tsx
    src/components/novel-setting/NovelSettingEditor.tsx
```

## 3. 每个组件的职责

- `App`：页面状态容器，负责加载项目列表、读取数据目录、调用创建/打开/保存/删除项目命令。
- `ProjectList`：展示本地项目索引，点击后打开项目详情，并提供删除项目入口。
- `CreateProjectForm`：收集项目名称、类型赛道、简介，提交创建项目。
- `ProjectDetail`：展示项目基础信息，支持编辑名称、类型、简介、当前章节进度，并提供删除当前项目入口。
- `projectService`：集中封装 Tauri `invoke` 调用，前端组件不要直接调用命令字符串。
- `ProviderList`：展示 API Provider 列表、状态、测试连接、极简聊天诊断、启用/禁用和删除入口。
- `ProviderForm`：收集 Provider 名称、Base URL、API Key、模型名、上下文/输出/输出 token 参数模式/采样参数、超时和备注。
- `providerService`：集中封装 Provider 相关 Tauri `invoke` 调用，不返回 API Key 原文。
- `ModelBindingPanel`：展示固定模块列表，支持为模块绑定启用中的 Provider，并支持清空绑定。
- `modelBindingService`：集中封装模块绑定相关 Tauri `invoke` 调用，只处理 Provider ID 和脱敏 Provider 信息。
- `NovelDesignPanel`：小说设计区域状态容器，负责读取已保存设计、生成草案、展示解析失败原始返回、手动保存。
- `IdeaInputForm`：收集小说初始想法并触发生成。
- `NovelDesignEditor`：展示并编辑小说设计字段，触发保存。
- `novelDesignService`：集中封装小说设计相关 Tauri `invoke` 调用。
- `SettingGenerationPanel`：设定生成区域状态容器，负责检测已保存小说设计、读取已保存设定、选择标准/保守兼容模式、执行极简聊天诊断、生成草案、展示解析失败原始返回、手动保存。
- `SettingRequirementForm`：收集补充设定要求并触发生成。
- `NovelSettingEditor`：展示并编辑项目设定字段，触发保存。
- `novelSettingService`：集中封装设定生成相关 Tauri `invoke` 调用。

## 4. 主要 className 和 data 属性说明

- `app-shell`：页面最外层容器。
- `app-header`：顶部信息区。
- `data-root`：本地数据目录展示区。
- `status-line`：状态提示条，使用 `data-status="info|error"` 标记状态。
- `section-switcher`：低保真区域切换。
- `section-tab`：区域切换按钮，使用 `data-active="true|false"` 标记当前区域。
- `workspace-layout`：主工作区布局。
- `workspace-single-column`：小说设计单列工作区布局。
- `workspace-sidebar`：项目列表侧栏。
- `workspace-main`：右侧主要操作区。
- `project-list-panel`：项目列表面板。
- `project-list-button`：单个项目入口，使用 `data-active="true|false"` 标记当前项目。
- `project-row-actions`：项目列表中的删除按钮区域。
- `create-project-form`：创建项目表单。
- `project-detail-panel`：项目详情面板。
- `project-detail-form`：项目详情编辑表单。
- `project-detail-actions`：项目详情中的保存与删除按钮区域。
- `provider-list-panel`：Provider 列表面板。
- `provider-summary-button`：单个 Provider 入口，使用 `data-active="true|false"` 标记当前 Provider。
- `provider-row-actions`：Provider 测试、启用/禁用、删除按钮区域。
- `provider-status`：Provider 状态文本，使用 `data-provider-status="untested|available|failed|disabled"`。
- `provider-form-panel`：Provider 表单面板。
- `secret-input-row`：API Key 输入与显示/隐藏按钮区域。
- `model-binding-panel`：模块模型绑定面板。
- `model-binding-list`：模块绑定列表。
- `model-binding-row`：单个模块绑定行，使用 `data-binding-state="unbound|bound|providerDisabled|providerMissing"` 标记状态。
- `model-binding-copy`：模块名称、说明、状态和当前 Provider 信息。
- `model-binding-controls`：Provider 下拉选择、保存绑定和清空按钮区域。
- `model-binding-status`：绑定状态提示。
- `novel-design-panel`：小说设计区域容器。
- `novel-design-idea-form`：初始想法输入与生成按钮区域。
- `novel-design-editor`：小说设计草案编辑区。
- `novel-design-field-list`：设计字段列表。
- `novel-design-field`：单个设计字段。
- `novel-design-meta`：设计更新时间等元信息。
- `novel-design-raw-response`：模型返回无法解析时的临时原始返回展示区。
- `setting-generation-panel`：设定生成区域容器。
- `setting-generation-diagnostics`：设定生成模式与极简聊天诊断区域。
- `setting-generation-requirement-form`：补充设定要求输入与生成按钮区域。
- `setting-generation-editor`：项目设定草案编辑区。
- `setting-generation-field-list`：设定字段列表。
- `setting-generation-field`：单个设定字段。
- `setting-generation-meta`：设定更新时间等元信息。
- `setting-generation-raw-response`：模型返回无法解析时的临时原始返回展示区。
- `local-status-line`：组件局部状态提示，使用 `data-status="info|error"`。
- `form-row`、`form-label`、`form-input`、`form-textarea`：通用表单结构。
- `primary-action`：主要提交按钮。
- `secondary-action`：次级操作按钮。
- `danger-action`：删除类操作按钮。

语义定位属性：

- `data-ui-page="local-workbench"`：当前页面。
- `data-ui-section="data-root"`：本地数据目录。
- `data-ui-section="workspace-switcher"`：区域切换。
- `data-ui-section="project-manager"`：项目管理区域。
- `data-ui-section="project-list"`：项目列表。
- `data-ui-section="create-project"`：创建项目。
- `data-ui-section="project-detail"`：项目详情。
- `data-ui-section="project-detail-empty"`：未选中项目时的空状态。
- `data-ui-section="provider-settings"`：API 设置区域。
- `data-ui-section="provider-list"`：Provider 列表。
- `data-ui-section="provider-form"`：Provider 表单。
- `data-ui-section="model-binding-panel"`：模块模型绑定。
- `data-ui-section="novel-design-workspace"`：小说设计工作区。
- `data-ui-section="novel-design-panel"`：小说设计面板。
- `data-ui-section="novel-design-empty"`：未打开项目时的小说设计空状态。
- `data-ui-section="novel-design-idea"`：小说初始想法输入区。
- `data-ui-section="novel-design-editor"`：小说设计草案编辑区。
- `data-ui-section="novel-design-raw-response"`：模型原始返回临时展示区。
- `data-ui-section="setting-generation-workspace"`：设定生成工作区。
- `data-ui-section="setting-generation-panel"`：设定生成面板。
- `data-ui-section="setting-generation-empty"`：未打开项目时的设定生成空状态。
- `data-ui-section="setting-generation-diagnostics"`：设定生成模式与极简聊天诊断区。
- `data-ui-section="setting-generation-requirement"`：补充设定要求输入区。
- `data-ui-section="setting-generation-editor"`：项目设定草案编辑区。
- `data-ui-section="setting-generation-raw-response"`：模型原始返回临时展示区。

## 5. 当前交互状态

- 初始加载：显示“正在读取本地项目列表...”。
- 空项目列表：显示“暂无小说项目。”。
- 创建项目：提交后刷新列表并选中新项目。
- 打开项目：读取 `project.json` 并显示详情。
- 保存项目：更新 SQLite 索引和项目目录内的 `project.json`。
- 删除项目：项目列表和项目详情均提供“删除项目”入口，点击后使用确认框提示“确定要删除项目《项目名》吗？此操作会删除本地项目目录，无法撤销。”。
- 删除项目成功：后端删除本地项目目录并清理 SQLite 项目索引，前端刷新项目列表；若删除的是当前打开项目，则清空项目详情。
- 删除项目失败：显示“项目删除失败：具体错误原因”，不清空误导状态。
- 新增 Provider：保存基础配置到 SQLite，API Key 写入系统 keyring。
- 编辑 Provider：可更新基础字段；API Key 留空表示不更换。
- API Key 显示/隐藏：默认密码框，仅显示用户当前输入内容，不回显已保存 API Key。
- 测试连接：调用 OpenAI 兼容 `GET {baseUrl}/models`，保存可用/失败状态。
- 连接测试 fallback：`/models` 不可用时自动轻量测试 `POST {baseUrl}/chat/completions`；UI 当前只显示低保真说明文案，不做复杂测试方式选择。
- 极简聊天诊断：API 设置区可直接发送最小 `chat/completions` 请求，只包含 `model`、`messages: ping`、`stream: false`，不保存响应正文。
- 启用/禁用 Provider：更新 Provider 状态。
- 删除 Provider：删除 SQLite 记录，并请求删除系统 keyring 中的 API Key。
- 模块绑定：在 API 设置区为固定模块选择启用中的 Provider。
- 清空绑定：移除指定模块的全局默认绑定。
- Provider 禁用：已有绑定显示“Provider 已禁用”。
- Provider 删除：已有绑定显示“Provider 已不存在”，不会导致界面崩溃。
- 模块绑定 resolve：只返回脱敏 Provider 信息，不返回 API Key。
- 小说设计入口：顶部区域切换新增“小说设计”。
- 未打开项目：小说设计区显示“请先在项目管理中打开一个小说项目。”。
- 读取已保存设计：打开项目后读取项目目录中的 `novel-design.json`，不加载章节正文、记忆账本或日志。
- 生成草案：调用 `novel_positioning` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions`。
- 生成成功：只更新界面草案，不自动保存到项目文件。
- 生成失败：显示脱敏错误，不展示 API Key。
- JSON 解析失败：显示错误，并在 `novel-design-raw-response` 临时展示模型原始返回，方便用户复制修正；不会写入日志或项目文件。
- 保存草案：点击保存后写入 `novel-design.json`，并同步更新 `novel-bible.md` 的小说设计标记区块。
- 重启读取：重新打开项目后可读取已保存设计。
- 设定生成入口：顶部区域切换新增“设定生成”。
- 设定生成未打开项目：显示“请先在项目管理中打开一个小说项目。”。
- 设定生成缺少小说设计：显示“请先在‘小说设计’中生成并保存 novel-design.json。”。
- 读取已保存设定：打开项目后读取项目目录中的 `novel-setting.json`，不加载章节正文、草稿、记忆账本、日志、导出目录或未来大纲文件。
- 生成设定草案：调用 `setting_generation` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions`。
- 设定生成模式：标准模式使用 Provider 参数；保守兼容模式不发送 `temperature`、`top_p` 和输出 token 参数，并使用更短提示词。
- 设定区极简聊天诊断：使用 `setting_generation` 绑定 Provider 发送最小 `chat/completions` 请求，不读取 `novel-design.json` 或 `novel-setting.json`，不写入项目文件。
- 生成设定成功：只更新界面草案，不自动保存到项目文件。
- 生成设定失败：显示脱敏错误，不展示 API Key。
- 设定 JSON 解析失败：显示错误，并在 `setting-generation-raw-response` 临时展示模型原始返回；不会写入日志或项目文件。
- 保存设定草案：点击保存后写入 `novel-setting.json`，并同步更新 `novel-bible.md` 的 `YUNYIN:SETTING` 标记区块，不修改 `YUNYIN:NOVEL_DESIGN` 区块。
- 重启读取：重新打开项目后可读取已保存设定。
- 错误状态：`status-line` 使用 `data-status="error"` 展示后端返回错误。
- 忙碌状态：表单和项目按钮会被禁用，避免重复提交。

## 6. UI 团队后续重点设计区域

- 顶部信息区的信息层级。
- 项目列表的可扫描性。
- 项目删除危险操作的确认弹窗和防误触体验。
- 创建项目与项目详情的布局关系。
- 状态提示和错误提示样式。
- 表单控件的视觉规范。
- 空状态文案和引导。
- 响应式布局细节。
- API 设置区的信息密度。
- Provider 状态和错误提示的视觉层级。
- API Key 输入区域的安全提示方式。
- 极简聊天诊断和失败诊断信息的展示层级。
- 模块绑定区的信息层级和批量设置体验。
- 小说设计区的信息结构、字段排版与保存状态提示。
- 模型原始返回展示区的错误恢复体验。
- 设定生成区的信息结构、长字段编辑体验、保存状态提示和前置条件引导。
- 设定生成标准/保守兼容模式的选择体验。

## 7. 不建议 UI 团队改动的功能逻辑

- `src/services/projectService.ts` 中的 Tauri 命令名和参数结构。
- `src/types/project.ts` 中与 Rust 后端一致的数据字段。
- `src/App.tsx` 中的创建、打开、保存、删除流程。
- `src-tauri/src/project_store.rs` 的本地目录生成、SQLite 索引和 `project.json` 同步逻辑。
- `src-tauri/src/project_store.rs` 的项目删除安全校验逻辑：前端只能传 `project_id`，不能传路径；后端必须从 SQLite 读取 `rootPath` 并校验其位于应用数据目录 `projects/` 下。
- `src-tauri/src/commands.rs` 的命令边界。
- `src/services/providerService.ts` 中的 Tauri 命令名和参数结构。
- `src/types/provider.ts` 中与 Rust 后端一致的数据字段。
- `src-tauri/src/provider_store.rs` 的 SQLite Provider 存储逻辑。
- `src-tauri/src/keyring_store.rs` 的系统凭据管理逻辑。
- `src-tauri/src/openai_compatible.rs` 的连接测试与脱敏错误逻辑。
- `src-tauri/src/provider_commands.rs` 的命令边界。
- `src/services/modelBindingService.ts` 中的 Tauri 命令名和参数结构。
- `src/types/modelBinding.ts` 中与 Rust 后端一致的数据字段和固定模块 key。
- `src-tauri/src/model_binding_store.rs` 的固定模块列表、SQLite 绑定存储和脱敏 resolve 逻辑。
- `src-tauri/src/model_binding_commands.rs` 的命令边界。
- `src/services/novelDesignService.ts` 中的 Tauri 命令名和参数结构。
- `src/types/novelDesign.ts` 中与 Rust 后端一致的数据字段。
- `src-tauri/src/novel_design.rs` 的 JSON 解析、keyring 读取、模型调用、`novel-design.json` 保存和 `novel-bible.md` 标记区块更新逻辑。
- `src/services/novelSettingService.ts` 中的 Tauri 命令名和参数结构。
- `src/types/novelSetting.ts` 中与 Rust 后端一致的数据字段。
- `src-tauri/src/novel_setting.rs` 的 JSON 解析、keyring 读取、模型调用、`novel-setting.json` 保存和 `novel-bible.md` 的 `YUNYIN:SETTING` 标记区块更新逻辑。
- `src-tauri/src/openai_compatible.rs` 的 OpenAI 兼容请求、连接测试与脱敏错误逻辑。

UI 团队不要把 API Key 放入列表、状态栏、错误详情、DOM `data-*` 属性或普通日志。API Key 输入框必须默认隐藏，且已保存 API Key 不应回显。
模块绑定区域只允许处理 `providerId` 和脱敏 Provider 信息，不要增加 API Key 展示或请求行为。
小说设计区域可以调整布局和字段呈现，但不要改变“生成成功不自动保存、用户点击保存后才写入项目文件”的逻辑。
项目删除按钮是危险操作，UI 团队后续可以重设计确认弹窗、防误触体验和视觉层级，但不能绕过后端路径安全校验，不能让前端直接传路径删除，也不能把删除小说项目扩展成删除 API Provider、模型绑定、全局设置或 keyring。
设定生成区域可以调整布局和字段呈现，但不要改变“只读取 novel-design.json、项目基础信息和用户补充要求”“极简聊天诊断不读写项目设定文件”“生成成功不自动保存”“保存时只维护 YUNYIN:SETTING 区块”的逻辑。

## 8. UI 团队可以安全修改的文件范围

可以安全修改：

- `src/styles.css`
- `src/components/ProjectList.tsx` 的展示结构，保留 props、打开项目回调和删除确认语义即可。
- `src/components/CreateProjectForm.tsx` 的表单布局，保留提交字段即可。
- `src/components/ProjectDetail.tsx` 的展示布局，保留保存字段和删除当前项目回调即可。
- `src/components/ProviderList.tsx` 的展示结构，保留 props、回调和不显示 API Key 的约束即可。
- `src/components/ProviderForm.tsx` 的表单布局，保留字段、API Key 默认隐藏和留空不更换语义即可。
- `src/components/ModelBindingPanel.tsx` 的展示结构，保留固定模块、只选择启用 Provider、状态提示和清空语义即可。
- `src/components/novel-design/NovelDesignPanel.tsx` 的展示结构，保留读取、生成、解析失败展示和保存语义即可。
- `src/components/novel-design/IdeaInputForm.tsx` 的表单布局，保留初始想法字段和生成回调即可。
- `src/components/novel-design/NovelDesignEditor.tsx` 的字段布局，保留字段 key 和保存回调即可。
- `src/components/novel-setting/SettingGenerationPanel.tsx` 的展示结构，保留前置小说设计检测、读取、生成模式、极简聊天诊断、解析失败展示和保存语义即可。
- `src/components/novel-setting/SettingRequirementForm.tsx` 的表单布局，保留补充设定要求字段和生成回调即可。
- `src/components/novel-setting/NovelSettingEditor.tsx` 的字段布局，保留字段 key 和保存回调即可。
- `src/App.tsx` 的页面布局结构，保留服务调用流程即可。

需要谨慎修改：

- `src/services/projectService.ts`
- `src/services/providerService.ts`
- `src/services/modelBindingService.ts`
- `src/services/novelDesignService.ts`
- `src/services/novelSettingService.ts`
- `src/types/project.ts`
- `src/types/provider.ts`
- `src/types/modelBinding.ts`
- `src/types/novelDesign.ts`
- `src/types/novelSetting.ts`
- `src-tauri/**`

## 9. Task 6 大纲生成区补充

当前“大纲生成”仍然是低保真功能骨架，已通过任务 6 人工 GUI 验收；最终视觉、信息层级和交互细节继续交给专业 UI 团队。

页面结构新增：

```text
OutlineGeneration
  Main: 生成模式 + 补充大纲要求 + 大纲蓝图草案编辑 + 原始返回临时展示 + 保存
```

组件树新增：

```text
src/components/novel-outline/OutlineGenerationPanel.tsx
  src/components/novel-outline/OutlineRequirementForm.tsx
  src/components/novel-outline/NovelOutlineEditor.tsx
```

组件职责：
- `OutlineGenerationPanel`：大纲生成区状态容器，负责检查已保存 `novel-design.json` 和 `novel-setting.json`、读取已保存 `novel-outline.json`、选择标准/保守兼容模式、生成草案、展示解析失败时的原始返回、手动保存。
- `OutlineRequirementForm`：收集补充大纲要求并触发生成；表单文案明确本轮不读取章节、草稿、记忆、日志、导出目录或生成历史。
- `NovelOutlineEditor`：展示并编辑大纲字段；保存时写入 `novel-outline.json` 并同步维护 `novel-bible.md` 的 `YUNYIN:OUTLINE` 标记区块。
- `novelOutlineService`：封装 `get_novel_outline`、`generate_novel_outline`、`save_novel_outline` 三个 Tauri 命令。

主要 className / data 属性：
- `outline-generation-panel`：大纲生成区容器。
- `outline-generation-requirement-form`：补充大纲要求输入与生成按钮区域。
- `outline-generation-diagnostics`：标准模式 / 保守兼容模式选择区域。
- `outline-generation-editor`：大纲草案编辑区。
- `outline-generation-field-list` / `outline-generation-field`：大纲字段列表与单字段容器。
- `outline-generation-meta`：生成模式、更新时间等元信息。
- `outline-generation-raw-response`：模型返回无法解析时的临时展示区。
- `data-ui-section="outline-generation-workspace"`、`outline-generation-panel`、`outline-generation-empty`、`outline-generation-mode`、`outline-generation-requirement`、`outline-generation-editor`、`outline-generation-raw-response`：供 UI 团队定位区域。

当前交互状态：
- 未打开项目：显示空状态。
- 缺少小说设计：提示先保存 `novel-design.json`。
- 缺少项目设定：提示先保存 `novel-setting.json`。
- 生成中：禁用按钮并显示等待提示。
- 生成成功但未保存：只更新前端草案，不写项目文件。
- JSON 解析失败：临时展示原始返回，不写 `novel-outline.json` 或 `novel-bible.md`。
- 保存成功：写入 `novel-outline.json`，只更新 `novel-bible.md` 的 `YUNYIN:OUTLINE` 区块。

UI 团队后续重点设计区域：
- 大纲字段较多，建议重新设计分组、折叠、字段说明和保存状态。
- 标准模式 / 保守兼容模式可以做成更清楚的分段控件，但不要改变底层含义。
- 原始返回临时展示区可以重设计为错误恢复面板。

不要改动的功能逻辑：
- 大纲生成只能读取 `project.json`、`novel-design.json`、`novel-setting.json` 和用户补充要求。
- 生成成功不能自动保存，必须用户点击保存后才写入项目文件。
- 保存时只能维护 `YUNYIN:OUTLINE` 区块，不能覆盖 `YUNYIN:NOVEL_DESIGN`、`YUNYIN:SETTING` 或用户手写内容。
- API Key 不能进入 UI、SQLite、`novel-outline.json`、`novel-bible.md`、日志或 DOM 属性。
- 前端不能绕过 `novelOutlineService` 直接拼接后端命令或写项目文件。

UI 团队可以安全修改：
- `src/components/novel-outline/OutlineGenerationPanel.tsx` 的展示结构，保留 props、状态流和服务调用语义。
- `src/components/novel-outline/OutlineRequirementForm.tsx` 的布局与说明文案，保留输入字段和生成回调。
- `src/components/novel-outline/NovelOutlineEditor.tsx` 的字段排版，保留字段 key 和保存回调。
- `src/styles.css` 中大纲相关 class 的视觉样式。

## 10. Task 7 单章创作草稿区补充

当前“单章创作”仍然是低保真功能骨架，已通过任务 7 人工 GUI 验收；它只生成和保存正文草稿，不代表正式章节入库体验。最终视觉、信息层级和交互细节继续交给专业 UI 团队。

页面结构新增：

```text
ChapterWriting
  Main: 前置条件提示 + 章节参数 + 生成模式 + 补充创作要求 + 正文草稿编辑 + 保存草稿
```

组件树新增：

```text
src/components/chapter-writing/ChapterWritingPanel.tsx
  src/components/chapter-writing/ChapterDraftForm.tsx
  src/components/chapter-writing/ChapterDraftEditor.tsx
```

组件职责：
- `ChapterWritingPanel`：单章创作区状态容器，负责检查 `novel-design.json`、`novel-setting.json`、`novel-outline.json`，读取指定章节草稿，触发生成，处理覆盖确认并保存草稿。
- `ChapterDraftForm`：收集章节号、章节标题、目标字数、生成模式和补充创作要求；触发“读取该章草稿”和“生成正文草稿”。
- `ChapterDraftEditor`：展示并编辑 Markdown 正文草稿；保存时写入 `drafts/chapter-0001.md` 和 `drafts/chapter-0001.json`。
- `chapterDraftService`：封装 `get_chapter_draft`、`generate_chapter_draft`、`save_chapter_draft` 三个 Tauri 命令。

主要 className / data 属性：
- `chapter-writing-panel`：单章创作区容器。
- `chapter-writing-form`：章节参数与生成表单。
- `chapter-writing-actions`：读取草稿与生成按钮区域。
- `chapter-writing-editor`：正文草稿编辑区。
- `chapter-writing-meta`：章节号、草稿状态、保存文件、更新时间等元信息。
- `chapter-writing-content`：Markdown 正文草稿输入框。
- `data-ui-section="chapter-writing-workspace"`、`chapter-writing-panel`、`chapter-writing-empty`、`chapter-writing-form`、`chapter-writing-editor`：供 UI 团队定位区域。

当前交互状态：
- 未打开项目：显示空状态。
- 缺少小说设计：提示先保存 `novel-design.json`。
- 缺少项目设定：提示先保存 `novel-setting.json`。
- 缺少大纲蓝图：提示先保存 `novel-outline.json`。
- 章节号 / 目标字数非法：显示错误，不发起请求。
- 生成中：禁用按钮并显示“正在调用模型生成正文草稿，耗时可能较长”。
- 生成成功但未保存：只更新前端草稿，不写项目文件。
- 保存时同章节草稿已存在：使用确认框提示覆盖；取消时不修改原草稿。
- 保存成功：只写入 `drafts/chapter-0001.md` 和 `drafts/chapter-0001.json`。

UI 团队后续重点设计区域：
- 单章创作表单与正文编辑器的空间关系。
- 草稿状态、覆盖确认和“非正式章节”的危险/边界提示。
- 长文本编辑体验、保存状态、错误恢复提示。

不要改动的功能逻辑：
- 单章创作只能读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json` 和用户表单内容。
- 生成成功不能自动保存，必须用户点击保存后才写入项目文件。
- 保存只能写入 `drafts/` 下的 `chapter-0001.md` 和 `chapter-0001.json`，不能写入 `chapters/`。
- 本轮不能更新 `memory/`、`novel-bible.md` 或 `project.currentChapter`。
- 章节文件名必须由后端根据正整数章节号生成，前端不能传路径。
- API Key 不能进入 UI、SQLite、草稿 Markdown、草稿 JSON、日志或 DOM 属性。

UI 团队可以安全修改：
- `src/components/chapter-writing/ChapterWritingPanel.tsx` 的展示结构，保留状态流、覆盖确认和服务调用语义。
- `src/components/chapter-writing/ChapterDraftForm.tsx` 的布局和说明文案，保留字段与回调。
- `src/components/chapter-writing/ChapterDraftEditor.tsx` 的编辑器布局，保留正文字段和保存回调。
- `src/styles.css` 中单章创作相关 class 的视觉样式。

当前没有引入 Tailwind、shadcn、Ant Design、Material UI、动画库、主题系统或品牌配色系统。API 设置区、模块绑定区、小说设计区、设定生成区、大纲生成区和单章创作区同样只做低保真功能骨架，后续视觉规范、布局细节、信息层级和交互动效由 UI 团队统一接手。
## 11. Task 1.2 数据目录设置区补充

当前“项目管理”区域新增 `DataRootSettings`，并已通过任务 1.2 人工 GUI 验收；它仍然是低保真功能骨架，最终视觉、路径选择器、确认弹窗和风险提示层级交给专业 UI 团队继续设计。

页面结构新增：

```text
ProjectManager
  Main
    DataRootSettings
      当前数据目录
      默认数据目录
      bootstrap-config.json 路径
      新数据目录输入框
      校验路径
      修改数据目录
      校验 / 迁移状态提示
```

组件职责：

- `DataRootSettings`：展示当前 activeDataRoot、默认数据目录和启动配置文件路径；提供手动输入新目录、路径校验、复制迁移与切换入口。
- `dataRootService`：封装 `get_default_data_root`、`validate_data_root_path`、`set_data_root`、`list_data_root_status` 四个 Tauri 命令。
- `src-tauri/src/bootstrap_config.rs`：维护默认 AppData 下的 `bootstrap-config.json`，读取 activeDataRoot，执行路径安全校验和复制迁移。
- `src-tauri/src/data_root_commands.rs`：向前端暴露数据目录相关命令。

主要 className / data 属性：

- `data-root-settings`：数据目录设置面板。
- `data-root-paths`：当前目录、默认目录、启动配置文件路径展示。
- `data-root-actions`：校验路径与修改数据目录按钮区域。
- `data-root-validation`：后端路径校验结果展示。
- `data-ui-section="data-root-settings"`：供 UI 团队定位数据目录设置区域。

当前交互状态：

- 初始读取：展示当前 activeDataRoot、默认目录和 bootstrap 配置路径。
- 校验路径：调用后端路径校验，不让前端自行判断安全性。
- 修改数据目录：先弹出“切换数据目录会复制当前项目索引和项目文件到新位置。旧目录不会自动删除。确认继续吗？”。
- 目标目录已有 `app.sqlite` 或 `projects/`：再次确认；本轮不做自动合并，不静默覆盖已有数据。
- 切换成功：刷新项目列表、Provider 列表和模型绑定，并清空当前打开项目详情，提示建议重启应用。
- 切换失败：不修改 activeDataRoot，不删除旧目录，展示后端返回的错误原因。

高风险说明：

- 数据目录切换是高风险操作。UI 团队可以重设计路径选择、确认弹窗、风险文案和成功/失败状态，但不能绕过后端路径安全校验。
- 前端不能直接传任意路径给后端删除、移动或覆盖；只能调用既有数据目录命令。
- UI 层不能把 API Key 当作项目数据迁移，也不能把 API Key 写入 bootstrap、SQLite、项目目录、DOM 属性或日志。
- `bootstrap-config.json` 永远位于默认 AppData/YunyinNovelFactory 下，只保存 `activeDataRoot` 和 `updatedAt`。
- 删除项目功能必须继续只作用于当前 activeDataRoot 下的 `projects/<project-id>`，不能被 UI 改造成路径删除。

UI 团队可以安全修改：

- `src/components/DataRootSettings.tsx` 的展示结构、按钮排列、路径选择体验和确认弹窗视觉。
- `src/styles.css` 中 `data-root-settings`、`data-root-paths`、`data-root-actions`、`data-root-validation` 相关样式。

不建议 UI 团队改动：

- `src/services/dataRootService.ts` 的命令名、参数结构和返回结构。
- `src-tauri/src/bootstrap_config.rs` 的路径校验、复制迁移、bootstrap 写入逻辑。
- `src-tauri/src/project_store.rs`、Provider、模型绑定、小说设计、设定、大纲和草稿模块对 activeDataRoot 的统一读取逻辑。

## 12. Task 8 章节质检区补充

当前“章节质检”区域已通过任务 8 人工 GUI 验收；它仍然是低保真功能骨架，最终视觉、报告阅读体验、字段排版、风险提示和空状态交给专业 UI 团队继续设计。该区域明确标注：质检报告仅供修改草稿参考，不代表正式入库。

页面结构新增：

```text
ChapterReview
  Main
    前置条件提示
    章节号输入
    生成模式选择
    读取草稿
    生成质检报告
    解析失败原始返回临时展示
    质检报告编辑区
    保存质检报告
```

组件树新增：

```text
src/components/chapter-review/ChapterReviewPanel.tsx
  src/components/chapter-review/ChapterReviewForm.tsx
  src/components/chapter-review/ChapterReviewEditor.tsx
```

组件职责：

- `ChapterReviewPanel`：章节质检状态容器；检查已保存的小说设计、项目设定和大纲蓝图；按章节号读取草稿和已保存报告；触发生成、解析失败展示和保存。
- `ChapterReviewForm`：收集章节号与标准/保守兼容模式，提供“读取草稿”和“生成质检报告”入口。
- `ChapterReviewEditor`：展示并编辑结构化质检报告字段，触发保存。
- `chapterReviewService`：封装 `get_chapter_review`、`generate_chapter_review`、`save_chapter_review` 三个 Tauri 命令。

主要 className / data 属性：

- `chapter-review-panel`：章节质检区容器。
- `chapter-review-form`：章节号、生成模式和操作按钮表单。
- `chapter-review-actions`：读取草稿与生成质检报告按钮区域。
- `chapter-review-editor`：质检报告编辑区。
- `chapter-review-meta`：章节号、标题、源草稿、状态和质检时间。
- `chapter-review-field-list` / `chapter-review-field`：质检报告字段列表。
- `chapter-review-raw-response`：模型返回无法解析时的前端临时展示区。
- `data-ui-section="chapter-review-workspace"`、`chapter-review-panel`、`chapter-review-form`、`chapter-review-editor`、`chapter-review-raw-response`：供 UI 团队定位。

当前交互状态：

- 未打开项目：显示空状态。
- 缺少 `novel-design.json`、`novel-setting.json` 或 `novel-outline.json`：显示前置条件提示。
- 读取草稿：按章节号读取 `drafts/chapter-0001.md`、`drafts/chapter-0001.json`，并尝试读取 `drafts/chapter-0001.review.json`。
- 生成中：按钮显示“质检中...”，并显示“正在调用模型生成章节质检报告，耗时可能较长。”。
- 生成成功但未保存：只更新前端报告草案，不写项目文件。
- JSON 解析失败：原始返回只临时展示在前端，不写日志、不写 `chapter-0001.review.json`。
- 保存成功：只写入 `drafts/chapter-0001.review.json`。

不建议 UI 团队改动的功能逻辑：

- 章节质检只能读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json`、对应章节草稿 Markdown 和草稿 JSON。
- 章节质检只能保存 `drafts/chapter-0001.review.json`。
- 不能自动改写 `drafts/chapter-0001.md` 或 `drafts/chapter-0001.json`。
- 不能写入 `chapters/`、`memory/`、`logs/`、`exports/` 或 `novel-bible.md`。
- 不能推进 `project.currentChapter`，不能做正史入库、记忆更新或自动续写。
- API Key 不能进入 UI、DOM 属性、SQLite、质检报告、草稿、日志或项目目录。

UI 团队可以安全修改：

- `src/components/chapter-review/ChapterReviewPanel.tsx` 的展示层级和空状态文案，保留服务调用语义。
- `src/components/chapter-review/ChapterReviewForm.tsx` 的布局和控件呈现，保留章节号、生成模式、读取和生成回调。
- `src/components/chapter-review/ChapterReviewEditor.tsx` 的字段排版与编辑体验，保留字段 key 和保存回调。
- `src/styles.css` 中章节质检相关 class 的视觉样式。
## 13. Task 9 正史入库区补充

当前“正史入库”区域已通过任务 9 人工 GUI 验收，但仍是低保真功能骨架，最终视觉、确认弹窗、风险提示层级和章节预览体验交给专业 UI 团队继续设计。该区域是高风险操作区，必须保留“草稿 -> 质检 -> 人工确认 -> 正史”的流程认知，不能设计成自动触发。

页面结构新增：

```text
ChapterCanon
  Main
    前置条件说明
    章节号输入
    读取入库预览
    草稿正文 / 草稿元信息 / 质检报告状态
    目标正史文件状态
    正史覆盖确认
    确认入库
    已入库章节查看
```

组件树新增：

```text
src/components/chapter-canon/ChapterCanonPanel.tsx
  src/components/chapter-canon/ChapterCanonForm.tsx
  src/components/chapter-canon/ChapterCanonViewer.tsx
```

组件职责：
- `ChapterCanonPanel`：正史入库状态容器，负责按章节号读取入库预览、处理覆盖确认、调用入库命令，并展示已入库章节。
- `ChapterCanonForm`：收集章节号，提供“读取入库预览”和“确认入库”入口。
- `ChapterCanonViewer`：只读展示已入库章节元信息和正式正文内容。
- `chapterCanonService`：封装 `prepare_canon_import`、`get_canon_chapter`、`import_canon_chapter` 三个 Tauri 命令。

主要 className / data 属性：
- `chapter-canon-panel`：正史入库区容器。
- `chapter-canon-form`：章节号与入库操作表单。
- `chapter-canon-actions`：读取预览与确认入库按钮区。
- `chapter-canon-preview`：草稿、质检和目标正史文件状态预览。
- `chapter-canon-viewer`：已入库章节查看区。
- `chapter-canon-meta`：正史入库元信息列表。
- `chapter-canon-content`：正式章节正文只读文本区。
- `data-ui-section="chapter-canon-workspace"`、`chapter-canon-panel`、`chapter-canon-form`、`chapter-canon-preview`、`chapter-canon-viewer`：供 UI 团队定位区域。

当前交互状态：
- 未打开项目：显示空状态。
- 章节号非法：前端提示“章节号必须是正整数”。
- 读取入库预览：显示草稿 Markdown、草稿 JSON、质检报告、目标正史文件是否存在。
- 缺少质检报告：禁止入库，并提示先生成并保存质检报告。
- 目标正史章节已存在：点击确认入库时使用确认框提示覆盖风险。
- 用户取消覆盖：不修改原正史章节。
- 入库成功：写入 `chapters/chapter-0001.md` 和 `chapters/chapter-0001.json`，并刷新已入库章节查看区。

不要改动的功能逻辑：
- 前端不能直接传文件路径，后端只能根据 `projectId` 和正整数 `chapterNumber` 生成路径。
- UI 团队可以重设计确认弹窗，但不能绕过后端覆盖校验。
- 不能把“入库”设计为自动触发，必须保留人工确认。
- 入库前必须检查草稿正文、草稿元信息和质检报告。
- 入库只允许写入 `chapters/` 对应章节文件，并更新 `project.currentChapter`；不能修改 `drafts/`、`memory/`、`novel-bible.md`、设计、设定或大纲文件。
- 正史入库不读取 keyring、不调用模型、不处理 API Key。

UI 团队可安全修改：
- `src/components/chapter-canon/ChapterCanonPanel.tsx` 的展示层级和提示文案，保留服务调用语义。
- `src/components/chapter-canon/ChapterCanonForm.tsx` 的控件布局和按钮呈现，保留章节号输入与两个回调。
- `src/components/chapter-canon/ChapterCanonViewer.tsx` 的预览布局，保留只读展示语义。
- `src/styles.css` 中 `chapter-canon-*` 相关低保真样式。

## 14. Task 10 记忆账本区域补充

任务 10 已通过人工 GUI 验收。当前“记忆账本”区域仍为低保真功能骨架，最终视觉、信息层级、账本展示方式和确认体验交给专业 UI 团队。该区域是长篇连续性核心区域，必须保留“只有正史章节进入记忆”的规则。

页面结构新增：

```text
MemoryUpdate
  Main
    前置说明：只根据正史章节更新，不读取未入库草稿
    章节号输入
    生成模式：标准 / 保守兼容
    读取正史与 memory 状态
    生成记忆更新草案
    模型原始返回临时展示（仅解析失败时）
    记忆草案编辑区
    保存记忆账本
```

组件树新增：

```text
src/components/memory-update/MemoryUpdatePanel.tsx
  src/components/memory-update/MemoryUpdateForm.tsx
  src/components/memory-update/MemoryUpdateEditor.tsx
```

组件职责：
- `MemoryUpdatePanel`：记忆账本状态容器，按章节号读取正史与 memory 状态，触发生成、解析失败展示、保存，并维护本地提示状态。
- `MemoryUpdateForm`：收集章节号和生成模式，提供“读取正史与 memory 状态”和“生成记忆更新草案”入口。
- `MemoryUpdateEditor`：展示并编辑 `global-summary.md` 标记区块内容，以及 characters/timeline/foreshadows/payoff-ledger/risks/style-profile 的 JSON 草案；保存前做前端 JSON 格式检查。
- `memoryUpdateService`：封装 `get_memory_update_state`、`generate_memory_update`、`save_memory_update` 三个 Tauri 命令。

主要 className / data 属性：
- `memory-update-panel`：记忆账本区域容器。
- `memory-update-form`：章节号、生成模式和操作按钮表单。
- `memory-update-actions`：读取状态与生成按钮区。
- `memory-update-state`：正史章节与 memory 文件状态区。
- `memory-file-status-list` / `memory-file-status`：memory 文件存在性和 JSON 有效性状态列表。
- `memory-update-editor`：记忆草案编辑区。
- `memory-json-editors` / `memory-json-field`：各 JSON 账本编辑区。
- `memory-update-raw-response`：模型返回无法解析时的前端临时展示区。
- `data-ui-section="memory-update-workspace"`、`memory-update-panel`、`memory-update-form`、`memory-update-state`、`memory-update-editor`：供 UI 团队定位。

当前交互状态：
- 未打开项目：显示空状态。
- 章节号非法：前端提示，不发起后端请求。
- 缺少 `chapters/chapter-0001.md` 或 `chapters/chapter-0001.json`：提示“该章节尚未入库为正史，请先完成正史入库后再更新记忆账本。”
- 已有 memory JSON 格式异常：显示异常文件名，后端拒绝覆盖该文件。
- 生成中：按钮禁用并显示“生成中...”，页面提示模型调用可能耗时。
- 生成成功但未保存：只更新前端草案，不写 `memory/`。
- JSON 解析失败：原始返回只临时显示在前端，不写入 `memory/` 或日志。
- 保存成功：只写入 `memory/global-summary.md`、`characters.json`、`timeline.json`、`foreshadows.json`、`payoff-ledger.json`、`risks.json`、`style-profile.json`。

UI 团队后续重点设计区域：
- 记忆文件状态展示可以重设计为更清晰的表格或分组。
- JSON 编辑区未来可以替换为更友好的结构化表单，但必须保持字段语义。
- “正史章节 -> 记忆草案 -> 人工确认保存”的流程提示需要更强的风险认知。

不要改动的功能逻辑：
- 只有 `chapters/` 中的正史章节能作为记忆主来源，不能让未入库草稿污染 `memory/`。
- `drafts/chapter-0001.review.json` 只能作为辅助参考，不能代替正史正文。
- 生成成功不能自动保存，必须由用户点击保存后才写入 `memory/`。
- 保存时后端按稳定键增量 upsert，未出现在本次草案中的旧记录默认保留。
- `global-summary.md` 只能维护 `YUNYIN:GLOBAL_SUMMARY` 标记区块，标记区块外用户手写内容必须保留。
- 记忆更新不能修改 `chapters/`、`drafts/`、`novel-bible.md`、`project.json`、Provider 或模型绑定。
- API Key 不能进入 UI、DOM 属性、SQLite、memory 文件、项目章节文件或普通日志。

UI 团队可以安全修改：
- `src/components/memory-update/MemoryUpdatePanel.tsx` 的展示层级和状态文案，保留服务调用语义。
- `src/components/memory-update/MemoryUpdateForm.tsx` 的布局和控件呈现，保留章节号、生成模式和两个操作入口。
- `src/components/memory-update/MemoryUpdateEditor.tsx` 的编辑体验，保留保存前 JSON 校验和 `onSaveDraft` 回调。
- `src/styles.css` 中 `memory-update-*`、`memory-json-*`、`memory-file-status-*` 相关低保真样式。

## 15. Task 11 章节管理 / 创作工作台区域补充

任务 11 已通过人工 GUI 验收，章节管理区已完成低保真功能骨架。当前“章节管理 / 创作工作台”区域可进入 UI 团队正式交接阶段；最终视觉、状态标签、表格密度、流程提示和快捷入口样式交给专业 UI 团队。章节管理区是流程总览，不是生成入口本身；它只读取当前 activeDataRoot 下的章节相关文件状态，不调用模型，不写项目文件。

当前主要功能区列表与职责：

- 项目管理：创建、打开、编辑保存、删除项目，以及数据目录设置。
- API 设置：管理 OpenAI 兼容 Provider、测试连接、诊断聊天接口。
- 模块模型绑定：为固定模块绑定全局默认 Provider。
- 小说设计：基于初始想法生成并保存 `novel-design.json`，同步项目圣经设计区块。
- 设定生成：基于设计生成并保存 `novel-setting.json`，同步项目圣经设定区块。
- 大纲生成：生成滚动蓝图并保存 `novel-outline.json`，同步项目圣经大纲区块。
- 单章创作：生成、编辑并保存 `drafts/chapter-0001.md` 与 `drafts/chapter-0001.json`。
- 章节质检：读取草稿并保存 `drafts/chapter-0001.review.json`。
- 正史入库：人工确认后将草稿写入 `chapters/`，并只前进更新 `project.currentChapter`。
- 记忆账本：只根据 `chapters/` 正史章节生成并保存 memory 账本。
- 章节管理：聚合每章草稿、质检、正史、记忆状态，展示下一步建议和项目相对路径。

章节生产主流程：

```text
小说设计 -> 设定生成 -> 大纲生成 -> 单章草稿 -> 章节质检 -> 正史入库 -> 记忆更新
```

页面结构新增：

```text
ChapterWorkbench
  Main
    前置说明：只读流程总览，不触发生成或写入
    当前项目 / project.currentChapter / 章节数量摘要
    刷新章节状态
    全局 warning 列表
    ChapterWorkflowTable
      章节号
      标题
      流程状态
      文件状态
      字数
      更新时间
      下一步建议
      低保真快捷入口
```

组件树新增：

```text
src/components/chapter-workbench/ChapterWorkbenchPanel.tsx
  src/components/chapter-workbench/ChapterWorkflowTable.tsx
```

组件职责：

- `ChapterWorkbenchPanel`：章节管理状态容器，读取 `get_chapter_workflow_status`，展示当前项目、`project.currentChapter`、全局 warning 和章节表格。
- `ChapterWorkflowTable`：低保真章节状态表格，展示每章流程状态、相关项目相对路径、warning 和下一步入口。
- `chapterWorkflowService`：封装 `get_chapter_workflow_status(project_id)` Tauri 命令。

主要 className / data 属性：

- `chapter-workbench-panel`：章节管理区域容器。
- `chapter-workbench-summary`：当前项目与进度摘要。
- `chapter-workbench-meta`：项目名、当前章节、章节数量。
- `chapter-workbench-actions`：刷新状态按钮区。
- `chapter-workbench-warning-list`：目录或 memory 全局异常提示。
- `chapter-workflow-table-wrapper`：章节列表表格容器。
- `chapter-workflow-table`：章节状态表格。
- `chapter-workflow-file-list`：每章相关文件状态列表。
- `chapter-workflow-file-status`：单个文件状态项。
- `chapter-workflow-next-action`：下一步建议与快捷入口。
- `data-ui-section="chapter-workbench-workspace"`、`chapter-workbench-panel`、`chapter-workflow-table`：供 UI 团队定位。

当前交互状态：

- 未打开项目：显示空状态。
- 正常读取：展示章节列表、`currentChapter`、字数、更新时间和项目相对路径。
- `drafts/`、`chapters/`、`memory/` 缺失：显示全局 warning。
- 草稿 Markdown/JSON 或正史 Markdown/JSON 缺失配对文件：在对应章节 warnings 中提示。
- `memory/timeline.json` 格式异常：显示全局 warning，不崩溃，不写文件。
- 快捷入口：仅切换到“单章创作 / 章节质检 / 正史入库 / 记忆账本”区域，不预填章节号。

UI 团队可以安全修改：

- `src/components/chapter-workbench/ChapterWorkbenchPanel.tsx` 的展示布局、空状态文案、摘要区呈现方式，保留 `getChapterWorkflowStatus` 调用语义。
- `src/components/chapter-workbench/ChapterWorkflowTable.tsx` 的表格布局、状态标签、路径展示和 warning 呈现，保留字段语义与快捷入口回调。
- `src/styles.css` 中 `chapter-workbench-*`、`chapter-workflow-*` 相关低保真样式。

不建议 UI 团队改动：

- `src-tauri/src/chapter_workbench.rs` 的章节状态判断、activeDataRoot 读取、项目相对路径返回和只读边界。
- `get_chapter_workflow_status(project_id)` 的命令名、返回结构和安全语义。
- API Key 安全边界：章节管理不能读取 keyring、API Key、Provider 明文密钥，不能把任何密钥写入 DOM、SQLite、项目文件或日志。
- activeDataRoot 安全边界：章节管理必须只读取当前 activeDataRoot，不能硬编码默认 AppData，不能读取旧目录。
- 正史入库安全边界：不能把“入库”设计成自动触发，不能绕过人工确认和后端覆盖校验。
- 记忆账本安全边界：只有 `chapters/` 中的正史章节能进入 memory，未入库草稿不能污染 memory，记忆更新不能自动无确认触发。

后续 UI 团队可以重设计整体视觉、布局密度、状态色、确认弹窗和导航体验，但不能改变核心业务流程，也不能绕过后端安全校验。

## 16. Task 12 导出区补充

当前“导出”区域用于本地文件输出，属于任务 12 的低保真功能骨架，并已通过人工 GUI 验收。该区域只负责把当前项目中已经存在的正式内容导出为本地文件，不调用模型，不生成新内容，不修改生成、质检、入库或记忆更新流程。

页面结构新增：

```text
Export
  Main
    前置说明：只导出当前 activeDataRoot 下的正式内容
    导出类型选择
    单章导出章节号输入
    导出目录输入
    导出前预览
    导出范围 / 来源文件 / warnings
    执行导出
    导出成功结果
```

组件树新增：

```text
src/components/export/ExportPanel.tsx
```

组件职责：

- `ExportPanel`：导出区状态容器，负责选择导出类型、收集导出目录、读取导出预览、执行导出并显示成功或失败状态。
- `exportService`：封装 `get_export_preview` 与 `export_project_content` 两个 Tauri 命令。
- `export.ts`：定义导出类型、导出预览和导出结果的前端类型。

主要 className / data 属性：

- `export-panel`：导出区容器。
- `export-form`：导出类型、章节号和导出目录表单。
- `export-actions`：预览和执行导出按钮区域。
- `export-preview`：导出范围预览区。
- `export-preview-meta`：导出类型、目标目录、文件名、章节范围、字数估算等元信息。
- `export-source-list`：来源文件列表，只显示项目相对路径。
- `export-warning-list`：导出 warning 列表。
- `export-result`：导出成功结果区。
- `data-ui-section="export-workspace"`、`export-panel`、`export-form`、`export-preview`、`export-result`：供 UI 团队定位。

当前支持的导出类型：

- 正史章节合集 Markdown：只读取 `chapters/` 下的正式章节 Markdown。
- 正史章节合集 TXT：只读取 `chapters/` 下的正式章节 Markdown，并输出尽量纯文本内容。
- 单章 Markdown：只读取指定 `chapters/chapter-0001.md` 与 `chapters/chapter-0001.json`。
- 项目资料包 Markdown：读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json` 和 `memory/` 下的记忆账本文件。

当前交互状态：

- 未打开项目：显示空状态。
- 导出目录为空、不是绝对路径、是文件、无权限或属于项目内部敏感目录：后端拒绝并返回清晰错误。
- 正文合集没有正史章节：预览显示“暂无可导出的正史章节。”，并禁止执行导出。
- 单章正史不存在：预览显示 warning，并禁止执行导出。
- 单章正史正文存在但元信息缺失：预览显示 warning，并禁止执行导出。
- 项目资料包中的 memory 文件缺失或 JSON 格式异常：以 warning 显示；异常 JSON 内容不会写入资料包。
- 导出成功：显示导出文件名、完整路径和写入字节数。

不要改动的功能逻辑：

- 导出正文只能读取 `chapters/` 正史章节，不能把 `drafts/` 草稿伪装成正式导出内容。
- 导出区不能导出 API Key、Provider 明文密钥、keyring 内容、`logs/`、完整 prompt 或模型响应日志。
- 前端只能传 `projectId`、`exportType`、`chapterNumber` 和 `exportDirectory`，不能传源文件路径。
- 导出目录必须由后端校验，不能让前端自行绕过目录安全检查。
- 导出功能不修改项目源文件，不删除、不移动、不覆盖项目文件。
- 导出功能不调用模型，不修改 Provider、模型绑定、生成、质检、入库或记忆更新流程。

UI 团队可以安全修改：

- `src/components/export/ExportPanel.tsx` 的展示层级、空状态、导出类型选择呈现、预览区和成功/失败提示文案。
- `src/styles.css` 中 `export-*` 相关低保真样式。

UI 团队可以美化导出类型、预览区、warnings 和成功提示，但必须保留“预览后导出”的流程认知，并继续让后端负责目录与源文件边界校验。
