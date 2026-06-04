import { invoke } from "@tauri-apps/api/core";
import type {
  GenerateNovelSettingInput,
  NovelSetting,
  NovelSettingDiagnosticResult,
  NovelSettingGenerationResult,
  SaveNovelSettingInput,
} from "../types/novelSetting";

export function getNovelSetting(projectId: string): Promise<NovelSetting | null> {
  return invoke<NovelSetting | null>("get_novel_setting", { projectId });
}

export function generateNovelSetting(
  input: GenerateNovelSettingInput,
): Promise<NovelSettingGenerationResult> {
  return invoke<NovelSettingGenerationResult>("generate_novel_setting", { input });
}

export function diagnoseNovelSettingMinimalGeneration(
  projectId: string,
): Promise<NovelSettingDiagnosticResult> {
  return invoke<NovelSettingDiagnosticResult>("diagnose_novel_setting_minimal_generation", {
    projectId,
  });
}

export function saveNovelSetting(input: SaveNovelSettingInput): Promise<NovelSetting> {
  return invoke<NovelSetting>("save_novel_setting", { input });
}
