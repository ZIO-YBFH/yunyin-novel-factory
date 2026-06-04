# Release Notes

## V0.1

V0.1 是云音小说工厂的本地优先功能骨架版本，已完成桌面端 GUI 回归验收和 UI v0.1 接入。当前重点是把中文长篇小说创作的核心流程跑通，并保留清晰的安全边界。

### 已完成能力

- 项目管理：创建、打开、编辑保存、删除本地小说项目。
- 自定义本地数据目录：支持复制迁移 `app.sqlite` 与 `projects/`，重启后使用新的 activeDataRoot。
- API Provider：支持 OpenAI 兼容 Provider 配置、连接测试、聊天接口诊断、启用/禁用、删除。
- API Key 安全：API Key 使用系统 keyring，SQLite 只保存 `hasApiKey`。
- 模块模型绑定：支持固定模块的全局默认 Provider 绑定。
- 小说设计：生成、编辑、保存 `novel-design.json`，同步项目圣经设计区块。
- 设定生成：生成、编辑、保存 `novel-setting.json`，同步项目圣经设定区块。
- 大纲生成：生成、编辑、保存滚动蓝图基础版 `novel-outline.json`，同步项目圣经大纲区块。
- 单章创作：生成、编辑、保存 `drafts/chapter-0001.md` 与草稿元信息。
- 章节质检：生成、编辑、保存 `drafts/chapter-0001.review.json`。
- 正史入库：人工确认后写入 `chapters/chapter-0001.md` 与正史元信息，`currentChapter` 只前进不回退。
- 记忆账本：只基于正史章节更新 `memory/` 下的连续性账本。
- 章节管理 / 创作工作台：汇总每章草稿、质检、正史、记忆状态和下一步建议。
- 基础导出：支持正史章节合集 Markdown / TXT、单章 Markdown、项目资料包 Markdown。
- UI v0.1：已完成桌面端回归验收并冻结为当前界面基线。

### 当前边界

- 不包含自动连续续写。
- 不包含 EPUB、Word、PDF 导出。
- 不包含云同步、账号系统或平台发布。
- 不包含复杂提示词模板系统和成本统计。
- 不会把草稿自动入库为正史。
- 不会让未入库草稿进入记忆账本。

### 安全说明

- API Key 不写入 SQLite、项目目录、日志或导出文件。
- 导出只读取允许范围内的正式内容和项目资料。
- 危险操作保留后端路径校验和人工确认。
