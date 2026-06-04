export type ChapterReviewMode = "standard" | "conservative";

export type ChapterReview = {
  chapterNumber: number;
  title: string;
  sourceDraftFile: string;
  reviewMode: string;
  status: "review" | string;
  overallResult: string;
  summary: string;
  continuityIssues: string;
  characterIssues: string;
  plotIssues: string;
  pacingIssues: string;
  styleIssues: string;
  logicIssues: string;
  forbiddenIssues: string;
  outlineAlignment: string;
  revisionSuggestions: string;
  positiveNotes: string;
  reviewedAt: string;
};

export type GenerateChapterReviewInput = {
  projectId: string;
  chapterNumber: number;
  reviewMode: ChapterReviewMode;
};

export type SaveChapterReviewInput = {
  projectId: string;
  review: ChapterReview;
};

export type ChapterReviewGenerationResult = {
  review: ChapterReview | null;
  rawResponse: string | null;
  error: string | null;
};
