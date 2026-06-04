import { invoke } from "@tauri-apps/api/core";
import type { ExportPreview, ExportProjectResult, ExportRequestInput } from "../types/export";

export function getExportPreview(input: ExportRequestInput): Promise<ExportPreview> {
  return invoke<ExportPreview>("get_export_preview", { input });
}

export function exportProjectContent(input: ExportRequestInput): Promise<ExportProjectResult> {
  return invoke<ExportProjectResult>("export_project_content", { input });
}
