import { invoke } from "@tauri-apps/api/core";
import type {
  ChapterDraft,
  GenerateChapterDraftInput,
  SaveChapterDraftInput,
} from "../types/chapterDraft";

export function getChapterDraft(
  projectId: string,
  chapterNumber: number,
): Promise<ChapterDraft | null> {
  return invoke<ChapterDraft | null>("get_chapter_draft", { projectId, chapterNumber });
}

export function generateChapterDraft(
  input: GenerateChapterDraftInput,
): Promise<ChapterDraft> {
  return invoke<ChapterDraft>("generate_chapter_draft", { input });
}

export function saveChapterDraft(input: SaveChapterDraftInput): Promise<ChapterDraft> {
  return invoke<ChapterDraft>("save_chapter_draft", { input });
}
