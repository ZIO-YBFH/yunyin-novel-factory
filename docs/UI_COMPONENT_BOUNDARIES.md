# UI Component Boundaries

本文档说明当前 React 组件、service、type 和 Tauri command 的边界。UI 团队可以重设计视觉和布局，但不能随意改变数据结构、后端命令和安全逻辑。

## 1. 总体原则

- React 组件负责展示、表单输入、局部状态和触发 service。
- `src/services/*` 负责封装 Tauri `invoke`，组件不要散落命令字符串。
- `src/types/*` 负责前端数据结构，与后端 serde camelCase 返回结构对应。
- `src-tauri/src/*` 负责数据读写、安全校验、模型调用和文件系统操作。
- UI 团队可以调整 DOM 层级和样式，但应保留关键 className / data 属性语义。

## 2. 页面与组件对应关系

### App 容器

文件：

- `src/App.tsx`

职责：

- 加载项目、Provider、模型绑定。
- 保存当前打开项目。
- 控制顶部区域切换。
- 传递各区域必要回调。

UI 可调整：

- 顶部布局。
- 区域切换呈现。
- 全局状态提示位置。

谨慎调整：

- `WorkspaceSection` 枚举。
- `setActiveSection` 相关跳转。
- `runWithNotice` 错误处理。

## 3. 项目管理组件

组件：

- `src/components/ProjectList.tsx`
- `src/components/CreateProjectForm.tsx`
- `src/components/ProjectDetail.tsx`
- `src/components/DataRootSettings.tsx`

可安全重构：

- 项目列表布局。
- 创建/编辑表单布局。
- 删除按钮视觉层级。
- 数据目录路径展示方式。
- 确认文案的排版和层级。

不要随意改：

- 删除项目必须通过 `deleteProject(project.id)`。
- 前端不能传任意路径给后端删除。
- `DataRootSettings` 必须调用后端路径校验和迁移命令。
- 切换数据目录后需要刷新项目、Provider 和模型绑定状态。

相关 service/type：

- `src/services/projectService.ts`
- `src/services/dataRootService.ts`
- `src/types/project.ts`
- `src/types/dataRoot.ts`

相关 Tauri command：

- `list_projects`
- `create_project`
- `open_project`
- `update_project`
- `delete_project`
- `get_data_root`
- `get_default_data_root`
- `validate_data_root_path`
- `set_data_root`
- `list_data_root_status`

## 4. API 设置与模型绑定组件

组件：

- `src/components/ProviderList.tsx`
- `src/components/ProviderForm.tsx`
- `src/components/ModelBindingPanel.tsx`

可安全重构：

- Provider 列表密度。
- 表单字段分组。
- API Key 显示/隐藏按钮样式。
- 测试结果展示。
- 模块绑定列表布局。

不要随意改：

- API Key 输入默认隐藏。
- Provider 列表不能显示完整 API Key。
- 删除 Provider 必须走后端命令并同步删除 keyring 中的 API Key。
- 已禁用 Provider 不能作为新绑定目标。
- 模块绑定只保存 `providerId`。

相关 service/type：

- `src/services/providerService.ts`
- `src/services/modelBindingService.ts`
- `src/types/provider.ts`
- `src/types/modelBinding.ts`

相关 Tauri command：

- `list_api_providers`
- `create_api_provider`
- `update_api_provider`
- `delete_api_provider`
- `set_api_provider_enabled`
- `test_api_provider_connection`
- `test_api_provider_chat_completion`
- `list_model_binding_modules`
- `list_model_bindings`
- `save_model_binding`
- `clear_model_binding`
- `resolve_model_binding`

## 5. 小说设计组件

组件：

- `src/components/novel-design/NovelDesignPanel.tsx`
- `src/components/novel-design/IdeaInputForm.tsx`
- `src/components/novel-design/NovelDesignEditor.tsx`

可安全重构：

- 初始想法输入区域。
- 字段编辑器布局。
- 原始返回展示区。
- 保存状态提示。

不要随意改：

- 生成成功但未保存时不能写项目文件。
- 保存才写 `novel-design.json` 和 `novel-bible.md` 指定区块。
- JSON 解析失败时不能自动落盘。

相关 service/type：

- `src/services/novelDesignService.ts`
- `src/types/novelDesign.ts`

相关 Tauri command：

- `get_novel_design`
- `generate_novel_design`
- `save_novel_design`

## 6. 设定生成组件

组件：

- `src/components/novel-setting/SettingGenerationPanel.tsx`
- `src/components/novel-setting/SettingRequirementForm.tsx`
- `src/components/novel-setting/NovelSettingEditor.tsx`

可安全重构：

- 补充设定要求输入区。
- 标准模式 / 保守兼容模式切换。
- 极简聊天诊断展示。
- 字段编辑器布局。

不要随意改：

- 必须先读取已保存小说设计。
- 生成成功但未保存时不能写项目文件。
- 保存只写 `novel-setting.json` 和 `YUNYIN:SETTING` 区块。

相关 service/type：

- `src/services/novelSettingService.ts`
- `src/types/novelSetting.ts`

相关 Tauri command：

- `get_novel_setting`
- `generate_novel_setting`
- `diagnose_novel_setting_minimal_generation`
- `save_novel_setting`

## 7. 大纲生成组件

组件：

- `src/components/novel-outline/OutlineGenerationPanel.tsx`
- `src/components/novel-outline/OutlineRequirementForm.tsx`
- `src/components/novel-outline/NovelOutlineEditor.tsx`

可安全重构：

- 补充大纲要求输入区。
- 大纲字段编辑器。
- 远粗近细结构的展示。

不要随意改：

- 大纲生成不应生成正文。
- 保存只写 `novel-outline.json` 和 `YUNYIN:OUTLINE` 区块。
- 不修改设计区块和设定区块。

相关 service/type：

- `src/services/novelOutlineService.ts`
- `src/types/novelOutline.ts`

相关 Tauri command：

- `get_novel_outline`
- `generate_novel_outline`
- `save_novel_outline`

## 8. 单章创作组件

组件：

- `src/components/chapter-writing/ChapterWritingPanel.tsx`
- `src/components/chapter-writing/ChapterDraftForm.tsx`
- `src/components/chapter-writing/ChapterDraftEditor.tsx`

可安全重构：

- 章节参数表单。
- 正文草稿编辑器。
- 覆盖确认呈现。

不要随意改：

- 本区域只能保存到 `drafts/`。
- 不写 `chapters/`。
- 不更新 memory。
- 不更新 `novel-bible.md`。
- 不推进 `project.currentChapter`。

相关 service/type：

- `src/services/chapterDraftService.ts`
- `src/types/chapterDraft.ts`

相关 Tauri command：

- `get_chapter_draft`
- `generate_chapter_draft`
- `save_chapter_draft`

## 9. 章节质检组件

组件：

- `src/components/chapter-review/ChapterReviewPanel.tsx`
- `src/components/chapter-review/ChapterReviewForm.tsx`
- `src/components/chapter-review/ChapterReviewEditor.tsx`

可安全重构：

- 质检报告字段展示。
- 报告编辑器。
- 错误和原始返回展示。

不要随意改：

- 质检只保存 `drafts/chapter-0001.review.json`。
- 不自动改写草稿。
- 不入库正史。
- 不更新 memory。

相关 service/type：

- `src/services/chapterReviewService.ts`
- `src/types/chapterReview.ts`

相关 Tauri command：

- `get_chapter_review`
- `generate_chapter_review`
- `save_chapter_review`

## 10. 正史入库组件

组件：

- `src/components/chapter-canon/ChapterCanonPanel.tsx`
- `src/components/chapter-canon/ChapterCanonForm.tsx`
- `src/components/chapter-canon/ChapterCanonViewer.tsx`

可安全重构：

- 入库预览布局。
- 覆盖确认弹窗。
- 已入库章节查看区。

不要随意改：

- 入库不能自动触发。
- 缺少质检报告时不能入库。
- 覆盖正史必须确认。
- 前端不能传文件路径。
- 后端根据 projectId 和 chapterNumber 生成路径。

相关 service/type：

- `src/services/chapterCanonService.ts`
- `src/types/chapterCanon.ts`

相关 Tauri command：

- `prepare_canon_import`
- `get_canon_chapter`
- `import_canon_chapter`

## 11. 记忆账本组件

组件：

- `src/components/memory-update/MemoryUpdatePanel.tsx`
- `src/components/memory-update/MemoryUpdateForm.tsx`
- `src/components/memory-update/MemoryUpdateEditor.tsx`

可安全重构：

- memory 文件状态展示。
- JSON 草案编辑体验。
- 保存确认与风险提示。

不要随意改：

- 只有 `chapters/` 正史章节能进入 memory。
- 未入库草稿不能作为主来源。
- 生成成功不能自动保存。
- 保存只写 `memory/`。

相关 service/type：

- `src/services/memoryUpdateService.ts`
- `src/types/memoryUpdate.ts`

相关 Tauri command：

- `get_memory_update_state`
- `generate_memory_update`
- `save_memory_update`

## 12. 章节管理 / 创作工作台组件

组件：

- `src/components/chapter-workbench/ChapterWorkbenchPanel.tsx`
- `src/components/chapter-workbench/ChapterWorkflowTable.tsx`

可安全重构：

- 表格布局。
- 状态标签。
- 文件路径展示方式。
- 下一步建议和快捷入口样式。

不要随意改：

- 章节管理是只读总览。
- 不调用模型。
- 不读取 keyring。
- 不修改项目文件。
- 只显示项目相对路径。
- 快捷入口只做区域跳转。

相关 service/type：

- `src/services/chapterWorkflowService.ts`
- `src/types/chapterWorkflow.ts`

相关 Tauri command：

- `get_chapter_workflow_status`

## 13. 建议保留的 className / data 语义

建议 UI 团队保留这些定位语义，便于测试和后续维护：

- `data-ui-page="local-workbench"`
- `data-ui-section="workspace-switcher"`
- `data-ui-section="project-manager"`
- `data-ui-section="provider-settings"`
- `data-ui-section="novel-design-workspace"`
- `data-ui-section="setting-generation-workspace"`
- `data-ui-section="outline-generation-workspace"`
- `data-ui-section="chapter-writing-workspace"`
- `data-ui-section="chapter-review-workspace"`
- `data-ui-section="chapter-canon-workspace"`
- `data-ui-section="memory-update-workspace"`
- `data-ui-section="chapter-workbench-workspace"`
- `data-status="info|error"`
- `data-active="true|false"`
- `data-binding-state`
- `data-provider-status`

核心 className 建议保留语义，即使视觉重写：

- `section-switcher`
- `section-tab`
- `status-line`
- `local-status-line`
- `workspace-layout`
- `workspace-single-column`
- `primary-action`
- `secondary-action`
- `danger-action`
- `form-row`
- `form-label`
- `form-input`
- `form-textarea`
