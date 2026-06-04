# UI Page Map

本文档说明当前页面和功能区地图。当前应用只有一个页面：本地工作台。页面内部通过区域切换呈现不同功能，不是多路由应用。

## 1. 全局页面结构

```text
App
  Header
    应用名称
    当前本地数据目录
  StatusLine
    全局操作状态 / 错误提示
  SectionSwitcher
    项目管理
    API 设置
    小说设计
    设定生成
    大纲生成
    单章创作
    章节质检
    正史入库
    记忆账本
    章节管理
  ActiveSection
```

关键定位：

- 页面根节点：`data-ui-page="local-workbench"`
- 顶部数据目录：`data-ui-section="data-root"`
- 区域切换：`data-ui-section="workspace-switcher"`

## 2. 项目管理

定位：`data-ui-section="project-manager"`

主要职责：

- 展示项目列表。
- 创建项目。
- 打开项目。
- 编辑并保存项目基础信息。
- 删除项目。
- 管理自定义数据目录。

主要组件：

- `ProjectList`
- `CreateProjectForm`
- `ProjectDetail`
- `DataRootSettings`

用户关键动作：

- 创建小说项目。
- 打开已有项目。
- 修改项目名称、类型、简介、当前章节。
- 删除项目。
- 查看和切换 activeDataRoot。

## 3. API 设置

定位：`data-ui-section="provider-settings"`

主要职责：

- 管理 OpenAI 兼容 API Provider。
- 保存多个 Provider。
- 使用 keyring 保存 API Key。
- 测试 `/models` 和 `/chat/completions`。
- 管理模块模型绑定。

主要组件：

- `ProviderList`
- `ProviderForm`
- `ModelBindingPanel`

用户关键动作：

- 新增 Provider。
- 编辑 Provider 参数。
- 隐藏/显示 API Key 输入。
- 测试连接。
- 测试聊天接口。
- 启用/禁用 Provider。
- 删除 Provider。
- 为模块绑定 Provider。

## 4. 模型绑定

位置：API 设置区内。

主要职责：

- 为固定模块绑定全局默认 Provider。
- 显示未绑定、Provider 已禁用、Provider 已不存在等状态。

固定模块：

- 小说定位：`novel_positioning`
- 设定生成：`setting_generation`
- 大纲生成：`outline_generation`
- 单章写作：`single_chapter_writing`
- 连续续写：`continuous_writing`
- 章节质检：`chapter_review`
- 记忆更新：`memory_update`
- 摘要压缩：`summary_compression`
- 改写润色：`rewrite_polish`

当前只做全局默认绑定，不做项目级覆盖 UI。

## 5. 小说设计

定位：`data-ui-section="novel-design-workspace"`

主要职责：

- 输入小说初始想法。
- 使用 `novel_positioning` 绑定 Provider 生成小说设计草案。
- 编辑草案。
- 保存 `novel-design.json`。
- 同步 `novel-bible.md` 的 `YUNYIN:NOVEL_DESIGN` 区块。

主要组件：

- `NovelDesignPanel`
- `IdeaInputForm`
- `NovelDesignEditor`

重要状态：

- 未打开项目。
- 未绑定 Provider。
- Provider 无 API Key。
- 生成中。
- JSON 解析失败。
- 未保存草案。
- 保存成功。

## 6. 设定生成

定位：`data-ui-section="setting-generation-workspace"`

主要职责：

- 读取已保存 `novel-design.json`。
- 输入补充设定要求。
- 使用 `setting_generation` 绑定 Provider 生成设定草案。
- 编辑草案。
- 保存 `novel-setting.json`。
- 同步 `novel-bible.md` 的 `YUNYIN:SETTING` 区块。

主要组件：

- `SettingGenerationPanel`
- `SettingRequirementForm`
- `NovelSettingEditor`

特别入口：

- 极简聊天诊断。
- 标准模式 / 保守兼容模式。

## 7. 大纲生成

定位：`data-ui-section="outline-generation-workspace"`

主要职责：

- 读取 `project.json`、`novel-design.json`、`novel-setting.json`。
- 输入补充大纲要求。
- 使用 `outline_generation` 绑定 Provider 生成滚动蓝图基础版。
- 编辑草案。
- 保存 `novel-outline.json`。
- 同步 `novel-bible.md` 的 `YUNYIN:OUTLINE` 区块。

主要组件：

- `OutlineGenerationPanel`
- `OutlineRequirementForm`
- `NovelOutlineEditor`

大纲原则：

- 远粗近细。
- 前 30 章中纲。
- 未来 5 章细纲。
- 下一章只给方向，不写正文。

## 8. 单章创作

定位：`data-ui-section="chapter-writing-workspace"`

主要职责：

- 读取项目基础信息、设计、设定、大纲。
- 输入章节号、标题、目标字数、补充要求。
- 使用 `single_chapter_writing` 绑定 Provider 生成正文草稿。
- 编辑草稿。
- 保存到 `drafts/chapter-0001.md` 和 `drafts/chapter-0001.json`。

主要组件：

- `ChapterWritingPanel`
- `ChapterDraftForm`
- `ChapterDraftEditor`

边界：

- 不写 `chapters/`。
- 不写 `memory/`。
- 不更新 `novel-bible.md`。
- 不推进 `project.currentChapter`。

## 9. 章节质检

定位：`data-ui-section="chapter-review-workspace"`

主要职责：

- 读取设计、设定、大纲、对应草稿 Markdown 与 JSON。
- 使用 `chapter_review` 绑定 Provider 生成结构化质检报告。
- 编辑报告。
- 保存到 `drafts/chapter-0001.review.json`。

主要组件：

- `ChapterReviewPanel`
- `ChapterReviewForm`
- `ChapterReviewEditor`

边界：

- 不自动改写正文。
- 不修改草稿文件。
- 不写 `chapters/`。
- 不写 `memory/`。
- 不更新 `project.currentChapter`。

## 10. 正史入库

定位：`data-ui-section="chapter-canon-workspace"`

主要职责：

- 读取对应草稿正文、草稿元信息和质检报告。
- 展示入库预览。
- 用户确认后写入 `chapters/chapter-0001.md` 和 `chapters/chapter-0001.json`。
- 入库成功后 `project.currentChapter` 只前进不回退。

主要组件：

- `ChapterCanonPanel`
- `ChapterCanonForm`
- `ChapterCanonViewer`

边界：

- 不调用模型。
- 不读取 API Key。
- 不修改草稿。
- 不修改 memory。
- 不自动触发。

## 11. 记忆账本

定位：`data-ui-section="memory-update-workspace"`

主要职责：

- 只读取 `chapters/` 中的正史章节作为主来源。
- 可辅助读取对应质检报告。
- 使用 `memory_update` 绑定 Provider 生成记忆更新草案。
- 编辑草案。
- 保存到 `memory/`。

主要组件：

- `MemoryUpdatePanel`
- `MemoryUpdateForm`
- `MemoryUpdateEditor`

写入文件：

- `memory/global-summary.md`
- `memory/characters.json`
- `memory/timeline.json`
- `memory/foreshadows.json`
- `memory/payoff-ledger.json`
- `memory/risks.json`
- `memory/style-profile.json`

边界：

- 未入库草稿不能进入 memory。
- 生成成功不自动保存。
- 保存不修改 `chapters/`、`drafts/`、`novel-bible.md`、`project.json`。

## 12. 章节管理 / 创作工作台

定位：`data-ui-section="chapter-workbench-workspace"`

主要职责：

- 展示章节列表。
- 展示 `project.currentChapter`。
- 展示每章草稿、质检、正史、记忆状态。
- 展示标题、字数、更新时间和项目相对路径。
- 展示下一步建议。
- 提供低保真区域跳转。

主要组件：

- `ChapterWorkbenchPanel`
- `ChapterWorkflowTable`

边界：

- 只读流程总览。
- 不调用模型。
- 不读取 keyring。
- 不修改项目文件。
- 快捷入口只切换区域，不自动执行任何动作。
