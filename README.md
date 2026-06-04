# 云音小说工厂

云音小说工厂是一个本地优先的桌面端中文长篇小说创作工作台。它用 Tauri + React + TypeScript + SQLite + 本地 Markdown/JSON 文件组织从项目管理、API Provider、小说设计、设定、大纲、草稿、质检、正史入库、记忆账本、章节管理到基础导出的完整 V0.1 功能骨架。

本项目采用 MIT License。当前版本强调本地数据安全和流程边界：API Key 只保存到系统 keyring，草稿不会自动进入正史，未入库章节不会进入记忆账本，导出不会包含 API Key、Provider 明文密钥、logs、prompt 或模型响应日志。

## 平台支持状态

- V0.1 主要开发与测试环境为 Windows。
- Linux / macOS 暂未作为正式支持平台。
- 项目采用 Tauri 架构，未来可评估跨平台打包。
- 暂不承诺 Linux AppImage / deb / rpm。
- 如果社区有需求，后续版本再增加 Linux 构建与测试流程。
- V0.1 Release 仅准备 Windows 专用免安装压缩包。
- 非 Windows 平台当前只建议开发者自行评估源码构建，不作为正式分发承诺。

任务 1：项目骨架与本地项目管理已完成，并已通过人工 GUI 验收。

任务 2：API 配置与模型连接测试已完成，并已通过人工 GUI 验收。

任务 3：模块级模型绑定已完成，并已通过人工 GUI 验收。

任务 4：小说设计向导已完成，并已通过人工 GUI 验收。

任务 5：设定生成 / 项目圣经扩展已完成，并已通过人工 GUI 验收。

任务 1.1：项目删除功能已完成，并已通过人工 GUI 验收。

任务 6：大纲生成 / 滚动蓝图基础版已完成，并已通过人工 GUI 验收。

任务 7：单章创作基础版已完成，并已通过人工 GUI 验收。

任务 1.2：自定义本地数据存储目录已完成，并已通过人工 GUI 验收。

任务 8：章节质检基础版已完成，并已通过人工 GUI 验收。

任务 9：正史入库基础版已完成，并已通过人工 GUI 验收。

任务 10：记忆账本更新基础版已完成，并已通过人工 GUI 验收。

任务 11：章节管理 / 创作工作台整理已完成，并已通过人工 GUI 验收。

UI v0.1 已完成桌面端回归验收并冻结当前 UI 版本；当前已完成 UI 统一改造。

任务 12：导出功能基础版已完成，并已通过人工 GUI 验收。

## 当前范围

- Tauri + React + TypeScript 桌面应用骨架。
- SQLite 项目索引。
- 本地项目目录与 `project.json`。
- 低保真项目管理界面：支持创建、打开、编辑保存、删除本地小说项目。
- OpenAI 兼容 API Provider 配置。
- 系统 keyring API Key 存储。
- Provider 连接测试。
- Provider 启用、禁用和删除。
- 全局默认模块级模型绑定。
- 低保真小说设计向导。
- `novel_positioning` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions` 调用。
- 小说设计草案编辑、保存与重启后读取。
- `novel-design.json` 本地结构化保存。
- `novel-bible.md` 小说设计标记区块同步更新。
- 低保真设定生成区域。
- `setting_generation` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions` 调用。
- 项目设定草案编辑、保存与重启后读取。
- `novel-setting.json` 本地结构化保存。
- `novel-bible.md` 设定标记区块同步更新。
- API Provider 极简聊天诊断。
- 输出 token 参数模式：`auto`、`max_tokens`、`max_completion_tokens`、不发送。
- 设定生成保守兼容模式。
- 设定生成失败时的脱敏诊断信息。
- 低保真大纲生成 / 滚动蓝图基础版区域。
- `outline_generation` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions` 调用。
- 大纲草案编辑、保存与重启后读取。
- `novel-outline.json` 本地结构化保存。
- `novel-bible.md` 大纲标记区块同步更新。
- 大纲生成标准模式 / 保守兼容模式。
- 低保真单章创作区域。
- `single_chapter_writing` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions` 调用。
- 单章 Markdown 正文草稿生成、编辑、保存与重启后读取。
- `drafts/chapter-0001.md` 正文草稿保存。
- `drafts/chapter-0001.json` 草稿元信息保存，`status` 为 `draft`。
- 同章节草稿覆盖确认。
- 自定义本地数据存储目录：可查看当前/默认数据目录，支持复制迁移 `app.sqlite` 与 `projects/`，迁移成功后通过默认 AppData 下的 `bootstrap-config.json` 记录 activeDataRoot，重启后继续使用新目录。
- 低保真章节质检区域。
- `chapter_review` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions` 调用。
- 章节质检报告生成、编辑、保存与重启后读取。
- `drafts/chapter-0001.review.json` 质检报告保存，`status` 为 `review`。
- 低保真正史入库区域。
- 正史入库预览：显示草稿正文、草稿元信息、质检报告和目标正史文件状态。
- 正史章节保存：确认入库后写入 `chapters/chapter-0001.md` 和 `chapters/chapter-0001.json`。
- 正史章节覆盖确认：重复入库同章节时必须确认覆盖，取消覆盖不修改原正史。
- `project.currentChapter` 入库后只前进不回退。
- 低保真记忆账本区域。
- `memory_update` 模块绑定 Provider 的 OpenAI 兼容 `chat/completions` 调用。
- 记忆更新草案生成、编辑、保存与重启后读取。
- 记忆文件：`memory/global-summary.md`、`memory/characters.json`、`memory/timeline.json`、`memory/foreshadows.json`、`memory/payoff-ledger.json`、`memory/risks.json`、`memory/style-profile.json`。
- 记忆更新只以 `chapters/` 正史章节为主来源，未入库草稿不会进入 memory。
- 记忆保存采用轻量增量 upsert，`global-summary.md` 只维护 `YUNYIN:GLOBAL_SUMMARY` 标记区块。
- 低保真章节管理 / 创作工作台区域。
- 章节列表、`project.currentChapter`、草稿状态、质检状态、正史状态、记忆更新状态展示。
- 章节标题、字数、更新时间、项目相对文件路径和下一步建议展示。
- 章节管理快捷入口只做区域跳转，不自动执行生成、质检、入库或记忆更新。
- 元信息缺失和 `memory/timeline.json` 异常时显示 warnings。
- UI v0.1 已接入：完成桌面端回归验收与 UI 统一改造，当前版本作为后续功能的界面基线。
- 低保真导出区域。
- 正史章节合集 Markdown 导出。
- 正史章节合集 TXT 导出。
- 单章 Markdown 导出。
- 项目资料包 Markdown 导出。
- 导出预览、导出目录校验、导出成功 / 失败提示。

当前不包含自动改写正文、自动续写、提示词模板系统、成本统计、EPUB、Word 或 PDF 导出。

## API Key 安全说明

- API Key 使用系统凭据管理 / keyring 保存。
- SQLite 只保存 Provider 基础字段和 `hasApiKey` 标记。
- Provider 列表和 UI 不回显已保存 API Key。
- 如果系统 keyring 不可用，应用只保存 Provider 基础信息，不保存 API Key，也不会降级为明文保存。
- 模块级模型绑定只保存 `providerId`，不读取 keyring，不复制完整 Provider 配置，不保存 API Key。

## 项目删除说明

- 删除项目只能通过 `project_id` 执行，前端不会也不能传入任意路径。
- 后端会从 SQLite 项目索引读取 `rootPath`，并校验该路径位于应用数据目录的 `projects/` 下。
- 删除顺序为：读取项目索引、校验路径、删除项目目录、删除 SQLite 项目索引。
- 如果项目目录删除失败，不会删除 SQLite 项目索引。
- 如果项目目录已不存在，会允许清理 SQLite 项目索引。
- 删除小说项目不会删除 API Provider、模型绑定、全局设置或 keyring 中的 API Key。

## Provider 连接测试说明

- 默认先测试 `GET {baseUrl}/models`。
- 如果 `/models` 不可用，会自动使用极小请求测试 `POST {baseUrl}/chat/completions`。
- 聊天接口测试只用于 Provider 连接探测，不是小说生成，但会产生极少量 token 消耗。
- Base URL 应填写到服务根路径，例如 `https://example.com/v1`，不要包含 `/chat/completions`。

## 模块级模型绑定说明

- 当前只支持全局默认绑定。
- 当前不支持项目级绑定 UI。
- 后续可扩展为“项目级模型绑定覆盖全局默认绑定”。

## 小说设计向导说明

- 当前只在已打开项目中使用。
- 生成时读取 `novel_positioning` 模块绑定的 Provider。
- API Key 仍只从系统 keyring 读取，不写入 SQLite、项目目录或普通日志。
- 生成成功后只在界面展示草案，不会自动写入项目文件。
- 用户点击保存后，才会写入项目目录下的 `novel-design.json`。
- 用户点击保存后，会同步维护 `novel-bible.md` 中的 `YUNYIN:NOVEL_DESIGN` 标记区块。
- 本轮默认使用 `max_tokens` 作为输出 token 参数，未来需扩展不同模型的 `max_tokens` / `max_completion_tokens` 兼容。

## 任务 5 方向说明

- 当前任务 5 选择先做“设定生成 / 项目圣经扩展”。
- 任务 5 已通过人工 GUI 验收。
- 单章创作已在任务 7 完成；章节质检已在任务 8 完成；正史入库已在任务 9 完成；记忆账本更新已在任务 10 完成；当前仍未实现自动续写。

## 设定生成说明

- 当前只在已打开项目中使用。
- 生成时只读取已保存的 `novel-design.json`、用户补充要求和必要项目基础信息。
- 本轮不读取章节正文、`drafts`、`memory`、`logs`、`exports` 或未来大纲文件。
- 生成时读取 `setting_generation` 模块绑定的 Provider。
- API Key 仍只从系统 keyring 读取，不写入 SQLite、项目目录或普通日志。
- 生成成功后只在界面展示草案，不会自动写入项目文件。
- 用户点击保存后，才会写入项目目录下的 `novel-setting.json`。
- 用户点击保存后，会同步维护 `novel-bible.md` 中的 `YUNYIN:SETTING` 标记区块，不修改 `YUNYIN:NOVEL_DESIGN` 区块。
- 支持极简聊天诊断，用最小 `chat/completions` 请求验证软件内 Provider 调用链路。
- 支持保守兼容模式，不发送 `temperature`、`top_p` 和输出 token 参数，并使用压缩 prompt。

## 大纲生成说明

- 当前只在已打开项目中使用。
- 生成时只读取 `project.json`、已保存的 `novel-design.json`、已保存的 `novel-setting.json` 和用户补充大纲要求。
- 本轮不读取章节正文、`drafts`、`memory`、`logs`、`exports`、未来正文文件、质检文件或生成历史。
- 生成时读取 `outline_generation` 模块绑定的 Provider。
- API Key 仍只从系统 keyring 读取，不写入 SQLite、项目目录或普通日志。
- 支持标准模式 / 保守兼容模式。
- 生成成功后只在界面展示草案，不会自动写入项目文件。
- 用户点击保存后，才会写入项目目录下的 `novel-outline.json`。
- 用户点击保存后，会同步维护 `novel-bible.md` 中的 `YUNYIN:OUTLINE` 标记区块，不修改 `YUNYIN:NOVEL_DESIGN` 或 `YUNYIN:SETTING` 区块。
- 当前大纲采用“远粗近细”的滚动蓝图基础版：全书主线粗纲、分卷 / 阶段结构、前 30 章中纲、未来 5 章细纲、下一章方向提示和后续单章创作可读取的蓝图摘要。
- 当前不生成单章正文、完整章节正文、场景卡、章节质检、记忆更新或自动续写。

## 单章创作说明

- 当前只在已打开项目中使用。
- 生成时只读取 `project.json`、已保存的 `novel-design.json`、已保存的 `novel-setting.json`、已保存的 `novel-outline.json` 和用户填写的章节参数。
- 本轮不读取 drafts 中其他草稿、`chapters`、`memory`、`logs`、`exports`、质检文件或生成历史。
- 生成时读取 `single_chapter_writing` 模块绑定的 Provider。
- API Key 仍只从系统 keyring 读取，不写入 SQLite、草稿 Markdown、草稿 JSON、项目目录其他文件或普通日志。
- 支持标准模式 / 保守兼容模式。
- 模型输出直接作为 Markdown 正文草稿处理，不要求 JSON。
- 生成成功后只在界面展示草稿，不会自动写入项目文件。
- 用户点击保存后，才会写入 `drafts/chapter-0001.md` 和 `drafts/chapter-0001.json`。
- 同章节草稿已存在时会提示确认覆盖，取消覆盖不会修改原草稿。
- 当前不写入 `chapters/` 正史目录，不更新 `memory/`，不更新 `novel-bible.md`，不自动推进 `project.currentChapter`。

## 章节质检说明

- 当前只在已打开项目中使用。
- 质检时只读取 `project.json`、已保存的 `novel-design.json`、已保存的 `novel-setting.json`、已保存的 `novel-outline.json`、对应章节草稿 Markdown 与草稿 JSON。
- 本轮不读取 `chapters/`、其他草稿、`memory/`、`logs/`、`exports/`、其他质检报告或生成历史。
- 生成时读取 `chapter_review` 模块绑定的 Provider。
- API Key 仍只从系统 keyring 读取，不写入 SQLite、质检报告、草稿、项目目录其他文件或普通日志。
- 支持标准模式 / 保守兼容模式。
- 生成成功后只在界面展示质检报告草案，不会自动写入项目文件。
- 用户点击保存后，才会写入 `drafts/chapter-0001.review.json`。
- 当前不自动改写正文，不修改 `drafts/chapter-0001.md` 或 `drafts/chapter-0001.json`，不写入 `chapters/`，不更新 `memory/`、`novel-bible.md` 或 `project.currentChapter`。

## 正史入库说明

- 当前只在已打开项目中使用。
- 入库时只读取 `project.json`、对应 `drafts/chapter-0001.md`、`drafts/chapter-0001.json` 和 `drafts/chapter-0001.review.json`。
- 缺少质检报告时禁止入库，必须先生成并保存章节质检报告。
- 用户确认入库后，才会写入 `chapters/chapter-0001.md` 和 `chapters/chapter-0001.json`。
- 重复入库同章节时会提示确认覆盖，取消覆盖不会修改原正史文件。
- 入库成功后 `project.currentChapter` 使用 `max(currentChapter, chapterNumber)`，只前进不回退。
- 当前不调用模型，不读取 keyring，不读取 API Key，不修改 `drafts/`、`memory/`、`novel-bible.md`、Provider 或模型绑定。

## 记忆账本说明

- 当前只在已打开项目中使用。
- 记忆更新只读取 `chapters/` 中的正史章节作为主内容来源，未入库草稿不会进入 memory。
- `drafts/chapter-0001.review.json` 只作为辅助参考。
- 生成时读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json` 和已有 memory 文件。
- 生成时读取 `memory_update` 模块绑定的 Provider。
- API Key 仍只从系统 keyring 读取，不写入 SQLite、memory、章节文件、项目目录其他文件或普通日志。
- 支持标准模式 / 保守兼容模式。
- 生成成功后只在界面展示草案，不会自动写入项目文件。
- 用户点击保存后，才会写入或更新 `memory/global-summary.md`、`memory/characters.json`、`memory/timeline.json`、`memory/foreshadows.json`、`memory/payoff-ledger.json`、`memory/risks.json`、`memory/style-profile.json`。
- 保存时采用轻量增量 upsert，未出现在本次草案中的旧记录默认保留。
- `global-summary.md` 只维护 `YUNYIN:GLOBAL_SUMMARY` 标记区块，标记区块外用户手写内容保留。
- 当前不修改 `chapters/`、`drafts/`、`novel-bible.md`、`project.json`、Provider 或模型绑定。

## 章节管理 / 创作工作台说明

- 当前只在已打开项目中使用。
- 章节管理是流程总览，不是生成入口本身。
- 章节状态全部基于当前 activeDataRoot 读取。
- 状态来源包括 `project.json`、`drafts/`、`chapters/`、`memory/timeline.json` 和 `memory/global-summary.md`。
- 展示章节列表、`project.currentChapter`、草稿状态、质检状态、正史状态、记忆更新状态、标题、字数、更新时间、项目相对文件路径和下一步建议。
- 快捷入口只做区域跳转，不自动执行生成、质检、入库或记忆更新。
- 元信息缺失时显示 warnings，方便用户回到对应流程补齐。
- 本区域不读取 keyring，不读取 API Key，不调用模型，不修改 `drafts/`、`chapters/`、`memory/`、`novel-bible.md`、Provider 或模型绑定。
- 任务 11 已通过人工 GUI 验收；当前功能骨架可进入 UI 团队正式交接阶段。

## 导出功能说明

- 当前只在已打开项目中使用。
- 支持导出正史章节合集 Markdown、正史章节合集 TXT、单章 Markdown 和项目资料包 Markdown。
- 正文导出只读取 `chapters/` 正史目录，不会把 `drafts/` 草稿当作正式正文导出。
- 项目资料包可以读取 `project.json`、`novel-design.json`、`novel-setting.json`、`novel-outline.json` 和 `memory/` 账本摘要。
- 导出前会显示预览，包括导出类型、目标目录、目标文件名、章节范围、来源文件、字数估算、warnings 和是否可导出。
- 导出目录由后端校验，不能是系统根目录、activeDataRoot、项目目录或项目内部敏感目录。
- 导出不会修改 `chapters/`、`drafts/`、`memory/`、`novel-bible.md` 或 `project.json`。
- 导出不会读取 keyring，不会导出 API Key、Provider 明文密钥、logs、prompt 或模型响应日志。

## 开源说明

- License：MIT。
- 当前版本：0.1.0。
- V0.1 发布包优先提供 Windows 免安装压缩包。
- 开源前请确认 `.gitignore` 生效，不提交 `node_modules/`、`dist/`、`src-tauri/target/`、`.env`、`app.sqlite`、`bootstrap-config.json`、`projects/`、`exports/`、`logs/` 或本地测试导出文件。
- 更多版本信息见 `RELEASE_NOTES.md`，后续路线见 `docs/ROADMAP.md`。

## 运行

```powershell
npm install
npm run tauri:dev
```

## 测试

```powershell
cd src-tauri
cargo test
```

## 本地数据

应用默认使用系统数据目录下的 `YunyinNovelFactory` 文件夹。Windows 通常位于 `%APPDATA%\YunyinNovelFactory`。
应用支持自定义 activeDataRoot。启动配置文件固定保存在默认 AppData/YunyinNovelFactory/bootstrap-config.json，只记录 `activeDataRoot` 与 `updatedAt`；切换目录时复制迁移 `app.sqlite` 和 `projects/`，旧目录不会自动删除，API Key 仍只保存在系统 keyring。
