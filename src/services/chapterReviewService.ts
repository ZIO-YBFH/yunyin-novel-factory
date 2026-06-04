import { invoke } from "@tauri-apps/api/core";
import type {
  ChapterReview,
  ChapterReviewGenerationResult,
  GenerateChapterReviewInput,
  SaveChapterReviewInput,
} from "../types/chapterReview";

export function getChapterReview(
  projectId: string,
  chapterNumber: number,
): Promise<ChapterReview | null> {
  return invoke<ChapterReview | null>("get_chapter_review", { projectId, chapterNumber });
}

export function generateChapterReview(
  input: GenerateChapterReviewInput,
): Promise<ChapterReviewGenerationResult> {
  return invoke<ChapterReviewGenerationResult>("generate_chapter_review", { input });
}

export function saveChapterReview(input: SaveChapterReviewInput): Promise<ChapterReview> {
  return invoke<ChapterReview>("save_chapter_review", { input });
}
