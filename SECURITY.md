# Security Policy

## 支持版本

当前开源版本为 `0.1.x`。安全问题优先在最新 `0.1.x` 上处理。

## 报告安全问题

如果你发现安全问题，请不要在公开 issue 中贴出 API Key、项目数据、日志全文或可复现密钥。建议通过私下渠道联系维护者，或先创建不含敏感信息的 issue，说明需要安全沟通。

报告中可以包含：

- 受影响版本；
- 操作系统；
- 问题类型；
- 最小复现步骤；
- 预期影响；
- 已确认不包含敏感信息的截图或脱敏日志。

## 安全边界

本项目的关键安全边界：

- API Key 只能保存在系统 keyring。
- SQLite 只能保存 Provider 基础配置和 `hasApiKey` 标记，不能保存 API Key 原文。
- 导出功能不能导出 API Key、Provider 明文密钥、logs、prompt 或模型响应日志。
- `activeDataRoot` 必须通过默认 AppData 下的 `bootstrap-config.json` 解析，业务模块不能硬编码旧数据目录。
- 前端不能传任意源文件路径给后端删除、覆盖、迁移或导出。
- 正史入库必须人工确认，不能自动触发。
- 记忆账本只能由 `chapters/` 正史章节更新，不能让未入库草稿污染 memory。

## 不应提交到仓库的内容

请不要提交：

- `.env` / `.env.*`
- `app.sqlite`
- `bootstrap-config.json`
- `projects/`
- `exports/`
- `logs/`
- 用户本地小说项目数据；
- API Key 或 Provider 明文密钥；
- 未脱敏错误日志；
- 未授权字体、品牌素材源文件。

## 依赖安全

依赖更新请同时确认：

- `npm run build` 通过；
- `cargo test` 通过；
- Tauri 权限配置没有扩大到不必要范围；
- 新依赖不会绕过 keyring、activeDataRoot 或路径安全校验。
