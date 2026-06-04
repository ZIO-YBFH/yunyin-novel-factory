import { invoke } from "@tauri-apps/api/core";
import type {
  DataRootStatus,
  DataRootSwitchResult,
  DataRootValidationResult,
  SetDataRootInput,
} from "../types/dataRoot";

export function getDefaultDataRoot(): Promise<string> {
  return invoke<string>("get_default_data_root");
}

export function validateDataRootPath(
  newPath: string,
): Promise<DataRootValidationResult> {
  return invoke<DataRootValidationResult>("validate_data_root_path", { newPath });
}

export function setDataRoot(input: SetDataRootInput): Promise<DataRootSwitchResult> {
  return invoke<DataRootSwitchResult>("set_data_root", { input });
}

export function listDataRootStatus(): Promise<DataRootStatus> {
  return invoke<DataRootStatus>("list_data_root_status");
}
