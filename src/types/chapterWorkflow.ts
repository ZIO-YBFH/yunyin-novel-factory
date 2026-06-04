export type ChapterWorkflowStage =
  | "notStarted"
  | "draft"
  | "reviewed"
  | "canon"
  | "memoryUpdated";

export type ChapterWorkflowStatus = {
  chapterNumber: number;
  title: string;
  workflowStage: ChapterWorkflowStage;
  draftExists: boolean;
  draftMetaExists: boolean;
  reviewExists: boolean;
  canonExists: boolean;
  canonMetaExists: boolean;
  memoryUpdated: boolean;
  draftFile: string | null;
  draftMetaFile: string | null;
  reviewFile: string | null;
  canonFile: string | null;
  canonMetaFile: string | null;
  wordCount: number;
  updatedAt: string | null;
  nextRecommendedAction: string;
  warnings: string[];
};

export type ChapterWorkflowOverview = {
  projectId: string;
  currentChapter: number;
  chapters: ChapterWorkflowStatus[];
  warnings: string[];
};

export type ChapterWorkflowTargetSection =
  | "chapterWriting"
  | "chapterReview"
  | "chapterCanon"
  | "memoryUpdate";
