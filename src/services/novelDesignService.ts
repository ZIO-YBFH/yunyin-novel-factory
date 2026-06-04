import { invoke } from "@tauri-apps/api/core";
import type {
  GenerateNovelDesignInput,
  NovelDesign,
  NovelDesignGenerationResult,
  SaveNovelDesignInput,
} from "../types/novelDesign";

export function getNovelDesign(projectId: string): Promise<NovelDesign | null> {
  return invoke<NovelDesign | null>("get_novel_design", { projectId });
}

export function generateNovelDesign(
  input: GenerateNovelDesignInput,
): Promise<NovelDesignGenerationResult> {
  return invoke<NovelDesignGenerationResult>("generate_novel_design", { input });
}

export function saveNovelDesign(input: SaveNovelDesignInput): Promise<NovelDesign> {
  return invoke<NovelDesign>("save_novel_design", { input });
}
