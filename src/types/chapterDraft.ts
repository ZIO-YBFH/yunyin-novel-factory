export type ChapterGenerationMode = "standard" | "conservative";

export type ChapterDraft = {
  chapterNumber: number;
  title: string;
  targetWords: number;
  userRequirement: string;
  generationMode: string;
  status: "draft" | string;
  contentFile: string;
  content: string;
  createdAt: string;
  updatedAt: string;
};

export type GenerateChapterDraftInput = {
  projectId: string;
  chapterNumber: number;
  title: string;
  targetWords: number;
  requirement: string;
  generationMode: ChapterGenerationMode;
};

export type SaveChapterDraftInput = {
  projectId: string;
  draft: ChapterDraft;
  overwrite: boolean;
};
