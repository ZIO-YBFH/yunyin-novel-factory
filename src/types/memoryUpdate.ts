export type MemoryGenerationMode = "standard" | "conservative";

export type CharacterMemory = {
  id: string;
  name: string;
  aliases: string[];
  role: string;
  identity: string;
  goals: string;
  status: string;
  relationships: string;
  secrets: string;
  noBreakRules: string;
  firstSeenChapter: number;
  lastSeenChapter: number;
  sourceChapters: number[];
  updatedAt: string;
};

export type TimelineMemory = {
  id: string;
  chapterNumber: number;
  chapterTitle: string;
  eventTime: string;
  location: string;
  event: string;
  impact: string;
  characters: string;
  continuityNotes: string;
  sourceChapterFile: string;
};

export type ForeshadowMemory = {
  id: string;
  description: string;
  status: "planted" | "pending" | "paidOff" | "risk" | string;
  plantedChapter: number;
  payoffChapter: number | null;
  evidence: string;
  riskNote: string;
};

export type PayoffMemory = {
  id: string;
  chapterNumber: number;
  type: string;
  description: string;
  setup: string;
  readerExpectation: string;
  emotionalEffect: string;
  sourceChapterFile: string;
};

export type RiskMemory = {
  id: string;
  chapterNumber: number;
  type: string;
  severity: "low" | "medium" | "high" | string;
  description: string;
  mitigation: string;
  status: string;
  sourceChapterFile: string;
};

export type StyleProfileMemory = {
  narrativeStyle: string;
  sentenceDensity: string;
  dialogueRatio: string;
  emotionTone: string;
  pacingPattern: string;
  commonTechniques: string;
  forbiddenExpressions: string;
  sourceChapters: number[];
  updatedAt: string;
};

export type MemoryUpdateDraft = {
  chapterNumber: number;
  sourceChapterFile: string;
  globalSummaryMarkdown: string;
  characters: CharacterMemory[];
  timeline: TimelineMemory[];
  foreshadows: ForeshadowMemory[];
  payoffLedger: PayoffMemory[];
  risks: RiskMemory[];
  styleProfile: StyleProfileMemory;
  generationMode: string;
  updatedAt: string;
};

export type MemoryFileStatus = {
  fileName: string;
  exists: boolean;
  valid: boolean;
  message: string;
};

export type MemoryUpdateState = {
  chapterNumber: number;
  sourceChapterFile: string;
  sourceChapterMetaFile: string;
  canonMarkdownExists: boolean;
  canonMetadataExists: boolean;
  reviewExists: boolean;
  reviewFile: string;
  memoryFiles: MemoryFileStatus[];
};

export type GenerateMemoryUpdateInput = {
  projectId: string;
  chapterNumber: number;
  generationMode: MemoryGenerationMode;
};

export type MemoryUpdateGenerationResult = {
  draft: MemoryUpdateDraft | null;
  rawResponse: string | null;
  error: string | null;
};

export type SaveMemoryUpdateInput = {
  projectId: string;
  draft: MemoryUpdateDraft;
};
