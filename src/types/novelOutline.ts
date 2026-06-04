export type NovelOutline = {
  designSourceSummary: string;
  settingSourceSummary: string;
  userRequirement: string;
  wholeBookMainline: string;
  volumeStructure: string;
  first30ChaptersOutline: string;
  next5ChaptersDetailedOutline: string;
  nextChapterDirection: string;
  keyPayoffPlan: string;
  foreshadowingPlan: string;
  conflictEscalationPath: string;
  continuityConstraints: string;
  blueprintSummaryForWriting: string;
  generationMode: string;
  updatedAt: string;
};

export type OutlineGenerationMode = "standard" | "conservative";

export type GenerateNovelOutlineInput = {
  projectId: string;
  requirement: string;
  generationMode: OutlineGenerationMode;
};

export type SaveNovelOutlineInput = {
  projectId: string;
  outline: NovelOutline;
};

export type NovelOutlineGenerationResult = {
  outline?: NovelOutline | null;
  rawResponse?: string | null;
  error?: string | null;
};
