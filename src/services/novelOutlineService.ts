import { invoke } from "@tauri-apps/api/core";
import type {
  GenerateNovelOutlineInput,
  NovelOutline,
  NovelOutlineGenerationResult,
  SaveNovelOutlineInput,
} from "../types/novelOutline";

export function getNovelOutline(projectId: string): Promise<NovelOutline | null> {
  return invoke<NovelOutline | null>("get_novel_outline", { projectId });
}

export function generateNovelOutline(
  input: GenerateNovelOutlineInput,
): Promise<NovelOutlineGenerationResult> {
  return invoke<NovelOutlineGenerationResult>("generate_novel_outline", { input });
}

export function saveNovelOutline(input: SaveNovelOutlineInput): Promise<NovelOutline> {
  return invoke<NovelOutline>("save_novel_outline", { input });
}
