export type NovelDesign = {
  idea: string;
  genre: string;
  targetReaders: string;
  platformStyle: string;
  sellingPoint: string;
  readerPromise: string;
  openingHook: string;
  emotionalHooks: string;
  coreConflict: string;
  protagonist: string;
  antagonistOrPressure: string;
  worldRules: string;
  writingStyle: string;
  forbiddenRules: string;
  updatedAt: string;
};

export type GenerateNovelDesignInput = {
  projectId: string;
  idea: string;
};

export type SaveNovelDesignInput = {
  projectId: string;
  design: NovelDesign;
};

export type NovelDesignGenerationResult = {
  design?: NovelDesign | null;
  rawResponse?: string | null;
  error?: string | null;
};

export const emptyNovelDesign: NovelDesign = {
  idea: "",
  genre: "",
  targetReaders: "",
  platformStyle: "",
  sellingPoint: "",
  readerPromise: "",
  openingHook: "",
  emotionalHooks: "",
  coreConflict: "",
  protagonist: "",
  antagonistOrPressure: "",
  worldRules: "",
  writingStyle: "",
  forbiddenRules: "",
  updatedAt: "",
};
