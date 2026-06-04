export type NovelSetting = {
  designSourceSummary: string;
  worldOverview: string;
  coreRules: string;
  protagonistDetail: string;
  antagonistDetail: string;
  supportingCharacters: string;
  factions: string;
  keyLocations: string;
  openingSituation: string;
  mainPlotDirection: string;
  relationshipDynamics: string;
  styleGuide: string;
  continuityRules: string;
  characterNoBreakRules: string;
  worldNoBreakRules: string;
  forbiddenRules: string;
  updatedAt: string;
};

export type SettingGenerationMode = "standard" | "conservative";

export type GenerateNovelSettingInput = {
  projectId: string;
  requirement: string;
  generationMode: SettingGenerationMode;
};

export type SaveNovelSettingInput = {
  projectId: string;
  setting: NovelSetting;
};

export type NovelSettingGenerationResult = {
  setting?: NovelSetting | null;
  rawResponse?: string | null;
  error?: string | null;
};

export type NovelSettingDiagnosticResult = {
  available: boolean;
  message: string;
};
