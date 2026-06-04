export type CanonImportPreview = {
  chapterNumber: number;
  title: string;
  draftFile: string;
  draftMetaFile: string;
  reviewFile: string;
  canonContentFile: string;
  canonMetaFile: string;
  draftMarkdownExists: boolean;
  draftMetadataExists: boolean;
  reviewExists: boolean;
  canonExists: boolean;
  currentChapter: number;
  nextCurrentChapter: number;
};

export type CanonChapter = {
  chapterNumber: number;
  title: string;
  status: "canon" | string;
  contentFile: string;
  sourceDraftFile: string;
  sourceDraftMetaFile: string;
  sourceReviewFile: string;
  targetWords: number;
  wordCount: number;
  content: string;
  importedAt: string;
  updatedAt: string;
};

export type ImportCanonChapterInput = {
  projectId: string;
  chapterNumber: number;
  overwrite: boolean;
};
