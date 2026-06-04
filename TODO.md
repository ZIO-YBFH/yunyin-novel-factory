# TODO

## 已完成：任务 1 项目骨架与本地项目管理

- [x] 创建 Tauri + React + TypeScript 项目骨架。
- [x] 建立 SQLite 项目索引。
- [x] 创建本地项目目录结构。
- [x] 支持项目列表、创建、打开、编辑保存。
- [x] 增加 UI 交接文档。
- [x] 通过人工 GUI 验收：启动、创建项目、打开项目、保存基础信息、重启恢复、本地路径生成。

## 已完成：任务 2 API 配置与模型连接测试

- [x] 任务 2：API 配置与模型连接测试方案确认。
- [x] 任务 2：实现 OpenAI 兼容 API Provider 新增、编辑、保存。
- [x] 任务 2：实现多 Provider 列表、启用/禁用、删除。
- [x] 任务 2：使用系统 keyring 保存 API Key，SQLite 只保存 `hasApiKey`。
- [x] 任务 2：实现 `GET {baseUrl}/models` 连接测试与状态保存。
- [x] 任务 2：更新低保真 API 设置区与 UI 交接文档。
- [x] 任务 2：通过人工 GUI 验收：新增 Provider、保存、重启保留、连接测试、脱敏错误、禁用、删除、无 API Key 明文。

## 已完成：任务 3 模块级模型绑定

- [x] 任务 3：模块级模型绑定方案确认。
- [x] 任务 3：实现固定模块列表。
- [x] 任务 3：实现全局默认模块绑定 Provider、保存和清空。
- [x] 任务 3：实现重启后绑定持久化。
- [x] 任务 3：实现未绑定、Provider 已禁用、Provider 已不存在状态提示。
- [x] 任务 3：实现脱敏 `resolve_model_binding`，只返回 Provider 非密钥字段。
- [x] 任务 3：更新低保真模块绑定 UI 与 UI 交接文档。
- [x] 任务 3：通过人工 GUI 验收：模块区域、固定模块列表、绑定、重启保留、清空、禁用/删除状态、无 API Key 明文。

## 已完成：任务 4 小说设计向导

- [x] 任务 4：小说设计向导方案确认。
- [x] 任务 4：实现已打开项目中的“小说设计”区域。
- [x] 任务 4：实现输入小说初始想法，并调用 `novel_positioning` 模块绑定的 Provider。
- [x] 任务 4：实现 OpenAI 兼容 `chat/completions` 小说设计草案生成。
- [x] 任务 4：实现模型返回轻量 JSON 解析：直接解析、代码块解析、第一个 JSON 对象解析。
- [x] 任务 4：实现草案编辑与手动保存。
- [x] 任务 4：保存后写入 `novel-design.json`，并同步更新 `novel-bible.md` 标记区块。
- [x] 任务 4：更新低保真小说设计 UI 与 UI 交接文档。
- [x] 任务 4：通过人工 GUI 验收：进入小说设计、生成草案、字段完整、编辑保存、重启保留、未保存不落盘、无 API Key 明文。

## 已完成：任务 5 设定生成 / 项目圣经扩展

- [x] 任务 5：方案确认，采用“设定生成 / 项目圣经扩展”，暂不进入单章创作基础版。
- [x] 任务 5：实现已打开项目中的“设定生成”区域。
- [x] 任务 5：读取已保存的 `novel-design.json`，未保存小说设计时给出提示。
- [x] 任务 5：实现补充设定要求输入，并调用 `setting_generation` 模块绑定的 Provider。
- [x] 任务 5：实现 OpenAI 兼容 `chat/completions` 项目设定草案生成。
- [x] 任务 5：实现模型返回轻量 JSON 解析：直接解析、代码块解析、第一个 JSON 对象解析。
- [x] 任务 5：实现草案编辑与手动保存。
- [x] 任务 5：保存后写入 `novel-setting.json`，并同步更新 `novel-bible.md` 的 `YUNYIN:SETTING` 标记区块。
- [x] 任务 5：更新低保真设定生成 UI 与 UI 交接文档。
- [x] 任务 5：修复真实生成兼容性，增加极简聊天诊断、`outputTokenParamMode`、保守兼容模式、正式 prompt 压缩和脱敏失败诊断。
- [x] 任务 5：通过人工 GUI 验收，设定生成可以正常完成。

## 已完成：任务 1.1 项目删除功能

- [x] 任务 1.1：在项目列表和项目详情中增加低保真“删除项目”入口。
- [x] 任务 1.1：删除前使用确认框提示“会删除本地项目目录，无法撤销”。
- [x] 任务 1.1：后端新增 `delete_project(project_id)`，只接受项目 ID，不接受前端路径。
- [x] 任务 1.1：删除前从 SQLite 读取项目 `rootPath`，并校验它位于应用数据目录 `projects/` 下。
- [x] 任务 1.1：删除项目目录后再删除 SQLite 项目索引；目录已不存在时允许清理索引。
- [x] 任务 1.1：删除当前打开项目后清空项目详情，刷新项目列表。
- [x] 任务 1.1：不影响 API Provider、模型绑定、全局设置或 keyring。
- [x] 任务 1.1：通过人工 GUI 验收：确认提示、取消不删除、确认后项目列表与本地目录同步删除，且不影响 API Provider、模型绑定、keyring 或全局设置。

## 已完成：任务 6 大纲生成 / 滚动蓝图基础版

- [x] 任务 6：方案确认，采用“远粗近细”的滚动蓝图基础版，暂不进入单章正文创作。
- [x] 任务 6：实现已打开项目中的“大纲生成”区域。
- [x] 任务 6：读取 `project.json`、`novel-design.json`、`novel-setting.json` 和用户补充大纲要求。
- [x] 任务 6：调用 `outline_generation` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions`。
- [x] 任务 6：支持标准模式 / 保守兼容模式。
- [x] 任务 6：生成可编辑大纲草案，字段包含全书主线粗纲、分卷 / 阶段结构、前 30 章中纲、未来 5 章细纲、下一章方向提示、爽点、伏笔、冲突升级和蓝图摘要。
- [x] 任务 6：生成成功但未保存时不写入 `novel-outline.json`，不更新 `novel-bible.md`。
- [x] 任务 6：保存后写入 `novel-outline.json`，并只同步更新 `novel-bible.md` 的 `YUNYIN:OUTLINE` 标记区块。
- [x] 任务 6：不修改 `YUNYIN:NOVEL_DESIGN`、`YUNYIN:SETTING` 或标记区块外用户手写内容。
- [x] 任务 6：更新低保真大纲生成 UI 与 UI 交接文档。
- [x] 任务 6：通过人工 GUI 验收：大纲生成、字段完整、编辑保存、重启保留、未保存不落盘、无 API Key 明文，且未出现正文、场景卡、质检、记忆更新、正史入库或自动续写。

## 已完成：任务 7 单章创作基础版

- [x] 任务 7：方案确认，采用“单章正文草稿”方式，暂不进入正史入库、章节质检或记忆更新。
- [x] 任务 7：实现已打开项目中的“单章创作”区域。
- [x] 任务 7：读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json` 和用户章节参数。
- [x] 任务 7：调用 `single_chapter_writing` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions`。
- [x] 任务 7：支持标准模式 / 保守兼容模式。
- [x] 任务 7：生成 Markdown 正文草稿，不要求 JSON，不生成大纲、场景卡、质检报告或解释说明。
- [x] 任务 7：草稿可编辑，生成成功但未保存时不写入 `drafts/`。
- [x] 任务 7：保存后写入 `drafts/chapter-0001.md` 和 `drafts/chapter-0001.json`，元信息 `status` 为 `draft`。
- [x] 任务 7：支持重启后按章节号读取已保存草稿。
- [x] 任务 7：保存同章节草稿时提示覆盖确认，取消覆盖时原草稿不变。
- [x] 任务 7：不写入 `chapters/`，不更新 `memory/`、`novel-bible.md`，不自动推进 `project.currentChapter`。
- [x] 任务 7：更新低保真单章创作 UI 与 UI 交接文档。
- [x] 任务 7：通过人工 GUI 验收：正文草稿生成、编辑、保存、重启读取、覆盖确认、安全边界和无 API Key 明文均通过。

## 已完成：任务 1.2 自定义本地数据存储目录

- [x] 任务 1.2：显示当前 activeDataRoot 与默认数据目录。
- [x] 任务 1.2：支持输入新的本地数据目录并由后端执行路径安全校验。
- [x] 任务 1.2：支持复制迁移当前 `app.sqlite` 与 `projects/` 到新目录。
- [x] 任务 1.2：迁移成功后写入默认 AppData 下的 `bootstrap-config.json`，重启后继续使用新 activeDataRoot。
- [x] 任务 1.2：项目、Provider、模型绑定、小说设计、设定、大纲与单章草稿模块统一使用 activeDataRoot。
- [x] 任务 1.2：旧目录不会被自动删除，API Key 仍只保存在系统 keyring。
- [x] 任务 1.2：通过人工 GUI 验收：路径校验、复制迁移、重启生效、新目录创建项目、Provider/绑定不丢失、删除项目仍限定当前 activeDataRoot、无 API Key 明文。

## 已完成：任务 8 章节质检基础版

- [x] 任务 8：实现已打开项目中的“章节质检”区域。
- [x] 任务 8：读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json`、对应章节草稿 Markdown 与草稿 JSON。
- [x] 任务 8：调用 `chapter_review` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions`。
- [x] 任务 8：支持标准模式 / 保守兼容模式。
- [x] 任务 8：生成结构化章节质检报告，报告字段完整且可编辑。
- [x] 任务 8：生成成功但未保存时不写入 `drafts/chapter-0001.review.json`。
- [x] 任务 8：保存后只写入 `drafts/chapter-0001.review.json`，重启后可读取。
- [x] 任务 8：不修改草稿 Markdown、草稿 JSON、`chapters/`、`memory/`、`novel-bible.md`、`project.json` 或 `currentChapter`。
- [x] 任务 8：确认使用当前 activeDataRoot，未发现 API Key 明文。
- [x] 任务 8：通过人工 GUI 验收。

## 已完成：任务 9 正史入库基础版

- [x] 任务 9：实现已打开项目中的“正史入库”区域。
- [x] 任务 9：支持按章节号读取入库预览，显示草稿正文、草稿元信息、质检报告和目标正史文件状态。
- [x] 任务 9：入库前强制要求存在 `drafts/chapter-0001.md`、`drafts/chapter-0001.json` 和 `drafts/chapter-0001.review.json`。
- [x] 任务 9：确认入库后写入 `chapters/chapter-0001.md` 和 `chapters/chapter-0001.json`。
- [x] 任务 9：重复入库同章节时要求覆盖确认，取消覆盖时原正史不变。
- [x] 任务 9：入库成功后 `project.currentChapter` 只前进不回退。
- [x] 任务 9：不调用模型，不修改 `drafts/`、`memory/`、`novel-bible.md`、Provider 或模型绑定。
- [x] 任务 9：确认使用当前 activeDataRoot，未发现 API Key 明文。
- [x] 任务 9：通过人工 GUI 验收。

## 已完成：任务 10 记忆账本更新基础版

- [x] 任务 10：实现已打开项目中的“记忆账本”区域。
- [x] 任务 10：只读取 `chapters/` 中的正史章节作为 memory 主来源，未入库草稿不会进入 memory。
- [x] 任务 10：读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json`、正史章节 Markdown/JSON、可选质检报告与已有 memory 文件。
- [x] 任务 10：调用 `memory_update` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions`，支持标准模式 / 保守兼容模式。
- [x] 任务 10：生成记忆更新草案，草案可编辑；生成成功但未保存时不写入 `memory/`。
- [x] 任务 10：保存后写入或更新 `memory/global-summary.md`、`characters.json`、`timeline.json`、`foreshadows.json`、`payoff-ledger.json`、`risks.json`、`style-profile.json`。
- [x] 任务 10：保存时轻量增量 upsert，已有 memory 不会被粗暴清空。
- [x] 任务 10：`global-summary.md` 只维护 `YUNYIN:GLOBAL_SUMMARY` 标记区块，标记区块外用户手写内容不会被覆盖。
- [x] 任务 10：不修改 `chapters/`、`drafts/`、`novel-bible.md`、`project.json`、Provider 或模型绑定。
- [x] 任务 10：确认使用当前 activeDataRoot，未发现 API Key 明文。
- [x] 任务 10：通过人工 GUI 验收。

## 已完成：任务 11 章节管理 / 创作工作台整理

- [x] 任务 11：实现已打开项目中的“章节管理 / 创作工作台”区域。
- [x] 任务 11：展示章节列表、`project.currentChapter`、草稿状态、质检状态、正史状态和记忆更新状态。
- [x] 任务 11：展示章节标题、字数、更新时间和项目相对文件路径。
- [x] 任务 11：根据章节状态展示下一步建议。
- [x] 任务 11：快捷入口只做区域跳转，不自动执行生成、质检、入库或记忆更新。
- [x] 任务 11：元信息缺失时显示清晰 warnings。
- [x] 任务 11：确认使用当前 activeDataRoot，未调用模型，未读取 keyring 或 API Key。
- [x] 任务 11：不修改 `drafts/`、`chapters/`、`memory/`、`novel-bible.md`、Provider 或模型绑定。
- [x] 任务 11：通过人工 GUI 验收。

## 已完成：UI 团队交接 / UI v0.1 接入

- [x] UI 团队交接文档包已整理完成。
- [x] UI v0.1 已完成桌面端回归验收。
- [x] 当前 UI 版本已冻结，可作为后续任务 12 的界面基线。
- [x] UI v0.1 已作为任务 12 导出区的界面基线，未做大规模 UI 重构。

## 已完成：任务 12 导出功能基础版

- [x] 任务 12：实现已打开项目中的“导出”区域。
- [x] 任务 12：支持正史章节合集 Markdown 导出。
- [x] 任务 12：支持正史章节合集 TXT 导出。
- [x] 任务 12：支持单章 Markdown 导出。
- [x] 任务 12：支持项目资料包 Markdown 导出。
- [x] 任务 12：实现导出前预览、导出目录校验和导出成功 / 失败提示。
- [x] 任务 12：正文导出只读取 `chapters/` 正史目录，不把 `drafts/` 草稿当作正式正文导出。
- [x] 任务 12：不导出 API Key、Provider 明文密钥、logs、prompt 或模型响应日志。
- [x] 任务 12：不修改 `chapters/`、`drafts/`、`memory/`、`novel-bible.md` 或 `project.json`。
- [x] 任务 12：确认使用当前 activeDataRoot。
- [x] 任务 12：通过人工 GUI 验收。

## 当前阶段

任务 13 暂停；当前进入 GitHub 开源前整理阶段，采用 MIT License，不新增业务功能。

## 后续扩展记录

- [ ] 未来可扩展为“项目级模型绑定覆盖全局默认绑定”，当前任务 3 只做全局默认绑定。
- [ ] 未来需扩展不同模型的输出 token 参数兼容，例如 `max_tokens` / `max_completion_tokens` 差异。
