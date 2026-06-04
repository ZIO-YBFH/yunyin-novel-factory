export type ExportType =
  | "canonCollectionMarkdown"
  | "canonCollectionTxt"
  | "singleChapterMarkdown"
  | "projectMaterialsMarkdown";

export type ExportRequestInput = {
  projectId: string;
  exportType: ExportType;
  chapterNumber?: number | null;
  exportDirectory: string;
};

export type ExportPreview = {
  exportType: ExportType;
  projectName: string;
  targetDirectory: string;
  targetFileName: string;
  includedChapterRange: string;
  sourceFiles: string[];
  estimatedWordCount: number;
  warnings: string[];
  canExport: boolean;
};

export type ExportProjectResult = {
  exportType: ExportType;
  outputFile: string;
  targetFileName: string;
  bytesWritten: number;
  message: string;
};
