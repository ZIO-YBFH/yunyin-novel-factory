import { invoke } from "@tauri-apps/api/core";
import type {
  CanonChapter,
  CanonImportPreview,
  ImportCanonChapterInput,
} from "../types/chapterCanon";

export function prepareCanonImport(
  projectId: string,
  chapterNumber: number,
): Promise<CanonImportPreview> {
  return invoke<CanonImportPreview>("prepare_canon_import", { projectId, chapterNumber });
}

export function getCanonChapter(
  projectId: string,
  chapterNumber: number,
): Promise<CanonChapter | null> {
  return invoke<CanonChapter | null>("get_canon_chapter", { projectId, chapterNumber });
}

export function importCanonChapter(input: ImportCanonChapterInput): Promise<CanonChapter> {
  return invoke<CanonChapter>("import_canon_chapter", { input });
}
