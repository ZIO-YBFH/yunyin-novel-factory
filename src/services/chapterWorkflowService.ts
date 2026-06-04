import { invoke } from "@tauri-apps/api/core";
import type { ChapterWorkflowOverview } from "../types/chapterWorkflow";

export function getChapterWorkflowStatus(projectId: string): Promise<ChapterWorkflowOverview> {
  return invoke<ChapterWorkflowOverview>("get_chapter_workflow_status", { projectId });
}
