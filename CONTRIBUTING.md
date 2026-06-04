# Contributing

感谢你关注云音小说工厂。本项目是一个本地优先的 Tauri 桌面应用，目标是帮助中文长篇小说作者完成从项目管理、设定、大纲、草稿、质检、正史入库、记忆账本到导出的基础创作流程。

## 开发环境

建议环境：

- Node.js 20.19+ 或 22.12+
- Rust stable
- Tauri 2.x 所需系统依赖

常用命令：

```powershell
npm install
npm run tauri:dev
```

后端测试：

```powershell
cd src-tauri
cargo test
```

前端构建：

```powershell
npm run build
```

## 贡献范围

欢迎贡献：

- Bug 修复；
- 文档改进；
- 本地存储、导出、章节流程等基础能力增强；
- 不破坏安全边界的 UI 可用性改进；
- 测试补充。

暂不建议在未讨论前直接加入：

- 云同步、账号系统、平台发布；
- 自动连续续写；
- 大规模提示词模板系统；
- 成本统计；
- EPUB / Word / PDF 等复杂导出；
- 大型 UI 框架重构。

## 开发原则

- 本地优先，项目数据默认保存在用户本机。
- 每轮只做一个明确任务，避免把生成、质检、入库、记忆更新混在一起。
- AI 生成草稿不会自动进入正史，也不会自动污染记忆账本。
- API Key 只能走系统 keyring，不能写入 SQLite、项目目录、日志或导出文件。
- 危险操作必须保留确认流程，前端不能直接传任意路径给后端删除、覆盖或迁移。

## 提交前检查

提交前请至少运行：

```powershell
npm run build
cd src-tauri
cargo test
```

并确认不会提交：

- `node_modules/`
- `dist/`
- `src-tauri/target/`
- `.env` 或 `.env.*`
- `app.sqlite`
- `bootstrap-config.json`
- `projects/`
- `exports/`
- `logs/`
- API Key、Provider 明文密钥、测试项目或导出文件。

## Pull Request 建议

PR 描述建议包含：

- 变更目的；
- 修改文件范围；
- 是否修改数据结构或 Tauri 命令；
- 安全边界是否受影响；
- 已执行的测试命令。
