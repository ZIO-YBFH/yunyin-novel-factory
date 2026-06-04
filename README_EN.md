# Yunyin Novel Factory

Yunyin Novel Factory is a local-first desktop writing workflow app for long-form Chinese fiction.

It is designed for authors who want AI assistance without losing control of their story canon, continuity, local files, or creative decisions. Instead of being a one-click novel generator, it organizes the full writing pipeline into clear steps: project setup, API configuration, model binding, story design, setting generation, outline planning, chapter drafting, chapter review, canon import, memory ledger updates, chapter workflow tracking, and local export.

The project is built with Tauri, React, TypeScript, SQLite, and local Markdown/JSON files. V0.1 is primarily developed and tested for Windows desktop use.

## Current Platform Status

- V0.1 was mainly developed and tested on Windows.
- Linux and macOS are not official supported platforms yet.
- The project uses Tauri, so future cross-platform packaging can be evaluated.
- Linux AppImage, deb, and rpm packages are not promised at this stage.
- If there is enough community demand, Linux build and test workflows may be added in later versions.
- V0.1 currently focuses on a Windows portable package.
- Non-Windows users may experiment with source builds, but this is not an official distribution commitment.

## What Problem Does It Solve?

Long-form fiction often fails not because one chapter is hard to write, but because continuity becomes difficult to manage over time.

Common pain points include:

- forgetting earlier settings after many chapters;
- characters drifting away from their goals, personalities, or constraints;
- planted foreshadowing never being paid off;
- drafts, reviewed text, and canon chapters getting mixed together;
- AI-generated text polluting the official story before the author confirms it;
- outlines being either too vague to guide writing or too detailed to stay flexible;
- juggling multiple OpenAI-compatible API providers and models;
- project materials being scattered across files with no clear workflow.

Yunyin's core principle is simple:

AI can assist, but the author confirms every important step.

## Who Is This For?

Yunyin is currently most suitable for:

- Chinese web novel authors;
- long-form fiction writers who care about continuity;
- writers who use multiple OpenAI-compatible providers;
- authors who want local project files instead of cloud-only workflows;
- developers or advanced users who want a transparent file-backed writing system;
- people who prefer a step-by-step creative workflow rather than automatic generation.

V0.1 is not intended to be a polished commercial writing suite. It is a functional foundation for a local-first AI-assisted writing workflow.

## Main Workflow

The recommended V0.1 workflow is:

1. Create or open a local novel project.
2. Configure one or more OpenAI-compatible API providers.
3. Bind providers to workflow modules.
4. Generate and save the story design.
5. Generate and save the project setting.
6. Generate and save a rolling outline blueprint.
7. Generate an editable chapter draft.
8. Review the draft with the chapter review module.
9. Manually import the reviewed draft into canon.
10. Update the memory ledger from canon chapters only.
11. Use the chapter management workbench to see progress.
12. Export canon content or project materials locally.

## Current V0.1 Features

### Local Project Management

- Create novel projects.
- Open existing projects.
- Edit and save basic project information.
- Delete projects with confirmation and backend path validation.
- Use a custom local data directory.
- Copy-migrate existing local data to a new data directory.

### API Provider Management

- Add multiple OpenAI-compatible API providers.
- Configure provider name, Base URL, API Key, model name, context/output settings, temperature, top_p, timeout, notes, and output token parameter mode.
- Store API Keys through the system keyring.
- Keep API Keys out of SQLite, project files, logs, exports, and UI lists.
- Test `/models`.
- Test `/chat/completions`.
- Use compatibility options for `max_tokens`, `max_completion_tokens`, or no output token parameter.

### Module-Level Model Binding

Bind saved providers to fixed workflow modules:

- story positioning;
- setting generation;
- outline generation;
- single chapter writing;
- continuous writing placeholder;
- chapter review;
- memory update;
- summary compression;
- rewrite and polish.

V0.1 uses global default bindings. Project-level overrides may be added later.

### Story Design

- Enter an initial story idea.
- Use the `novel_positioning` module binding.
- Generate an editable story design draft.
- Save to `novel-design.json`.
- Update only the dedicated story design block in `novel-bible.md`.

### Setting Generation

- Read the saved story design.
- Add extra setting requirements.
- Use the `setting_generation` module binding.
- Generate an editable project setting draft.
- Save to `novel-setting.json`.
- Update only the dedicated setting block in `novel-bible.md`.
- Includes conservative compatibility mode and redacted diagnostics for provider issues.

### Outline Blueprint

- Read `project.json`, `novel-design.json`, and `novel-setting.json`.
- Use the `outline_generation` module binding.
- Generate a rolling blueprint instead of hundreds of detailed chapters.
- Save to `novel-outline.json`.
- Update only the outline block in `novel-bible.md`.

The V0.1 outline structure focuses on:

- whole-book mainline;
- volume or phase structure;
- first 30 chapters as a medium outline;
- next 5 chapters as a detailed outline;
- next chapter direction;
- payoff plan;
- foreshadowing plan;
- conflict escalation path;
- continuity constraints;
- summary for later chapter writing.

### Single Chapter Drafting

- Read project, design, setting, and outline files.
- Enter chapter number, title, target word count, and extra writing requirements.
- Use the `single_chapter_writing` module binding.
- Generate editable Markdown chapter drafts.
- Save to `drafts/chapter-0001.md` and `drafts/chapter-0001.json`.
- Drafts are never automatically written into `chapters/`.

### Chapter Review

- Read the selected draft and project context.
- Use the `chapter_review` module binding.
- Generate an editable structured review report.
- Save to `drafts/chapter-0001.review.json`.
- The review does not modify the draft automatically.

### Canon Import

- Import a reviewed draft into official canon only after manual confirmation.
- Require draft Markdown, draft metadata, and review report.
- Save canon content to `chapters/chapter-0001.md`.
- Save canon metadata to `chapters/chapter-0001.json`.
- Update `project.currentChapter` forward only.
- Never modify drafts, memory, or `novel-bible.md` during canon import.

### Memory Ledger

Memory is updated from canon chapters only.

Current memory files:

- `memory/global-summary.md`
- `memory/characters.json`
- `memory/timeline.json`
- `memory/foreshadows.json`
- `memory/payoff-ledger.json`
- `memory/risks.json`
- `memory/style-profile.json`

The memory system helps track:

- global story progress;
- character states and no-break rules;
- timeline events;
- foreshadowing;
- payoffs;
- risks;
- writing style.

Unimported drafts do not enter memory.

### Chapter Management Workbench

The chapter management area shows:

- chapter list;
- draft status;
- review status;
- canon status;
- memory update status;
- title;
- word count;
- update time;
- project-relative file paths;
- next recommended action.

It is a workflow overview, not an automatic generation button.

### Local Export

V0.1 supports local export for:

- canon chapter collection as Markdown;
- canon chapter collection as TXT;
- single canon chapter as Markdown;
- project material pack as Markdown.

Exports read from canon chapters and project materials. Drafts are not treated as official story text.

## Local Data Model

Yunyin stores project data locally.

Typical structure:

```text
<activeDataRoot>/
  app.sqlite
  projects/
    <project-id>/
      project.json
      novel-design.json
      novel-setting.json
      novel-outline.json
      drafts/
      chapters/
      memory/
      outline/
      exports/
      logs/
```

The active data root can be customized. A small bootstrap config in the default app data directory records the current active data root.

API Keys are not stored in these project files. They are stored through the system keyring.

## Safety Principles

Yunyin V0.1 is intentionally conservative:

- AI output becomes a draft first.
- Drafts do not become canon automatically.
- Canon import requires manual confirmation.
- Memory only reads canon chapters.
- API Keys are stored through keyring, not plain project files.
- Export does not include API Keys, provider secrets, logs, prompts, or raw model responses.
- Dangerous operations such as project deletion and data directory migration require confirmation.
- The frontend does not pass arbitrary source file paths for backend deletion, overwrite, or export operations.

## FAQ

### Is this a cloud service?

No. Yunyin is a local-first desktop app. Your novel project files are stored on your own machine unless you manually move or share them.

### Does the app include a built-in model?

No. You configure your own OpenAI-compatible API provider. The app supports multiple providers and module-level binding.

### Are API Keys stored safely?

API Keys are stored through the system keyring. SQLite only stores provider metadata such as `hasApiKey`. API Keys are not written to project files, exports, ordinary logs, or provider lists.

### Can it work with third-party OpenAI-compatible services?

Yes, as long as the service is compatible enough with `/v1/chat/completions`. Some providers do not expose `/models`, so the app includes a chat interface diagnostic and conservative compatibility modes.

### What if my provider does not support `max_tokens`?

Provider settings include an output token parameter mode:

- automatic compatibility;
- `max_tokens`;
- `max_completion_tokens`;
- no output token parameter.

If generation fails with provider-specific errors, try lowering max output, increasing timeout, or switching the output token parameter mode.

### Why does the app separate drafts from canon chapters?

This is deliberate. Drafts are editable working text. Canon chapters are official story text confirmed by the author. This prevents accidental AI output from polluting the real story.

### Can memory be updated from drafts?

No. Memory updates only read `chapters/` canon files as the main source. Review files may be used as auxiliary references, but drafts are not allowed to become memory by themselves.

### Does canon import automatically update memory?

No. Canon import and memory update are separate manual steps in V0.1. This keeps the workflow transparent and reversible at the human decision level.

### Does export include drafts?

No. Official story export reads from `chapters/` only. Project material export can include design, setting, outline, and memory summaries, but not draft chapter text.

### Does export include secrets?

No. Export does not include API Keys, provider secrets, keyring data, logs, prompts, or raw model responses.

### Can I move the local data directory?

Yes. V0.1 supports custom local data directories through copy migration. The old directory is not deleted automatically.

### Can I delete a project?

Yes, but deletion requires confirmation. The backend only deletes projects registered in SQLite and validates that the target path is inside the active data root's `projects/` directory.

### Is automatic continuous writing available?

Not in V0.1. Continuous writing is reserved for later versions. The current version focuses on a safer manual-confirmation workflow.

### Is Linux or macOS supported?

Not officially in V0.1. The app uses Tauri, so future cross-platform packaging is possible, but Windows is the current tested target.

## Development

Install dependencies:

```bash
npm install
```

Run the frontend dev server:

```bash
npm run dev
```

Run the Tauri app in development mode:

```bash
npm run tauri:dev
```

Build:

```bash
npm run build
npm run tauri:build
```

## License

MIT License.

See [LICENSE](LICENSE).
