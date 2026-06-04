import { invoke } from "@tauri-apps/api/core";
import type {
  GenerateMemoryUpdateInput,
  MemoryUpdateDraft,
  MemoryUpdateGenerationResult,
  MemoryUpdateState,
  SaveMemoryUpdateInput,
} from "../types/memoryUpdate";

export function getMemoryUpdateState(
  projectId: string,
  chapterNumber: number,
): Promise<MemoryUpdateState> {
  return invoke<MemoryUpdateState>("get_memory_update_state", { projectId, chapterNumber });
}

export function generateMemoryUpdate(
  input: GenerateMemoryUpdateInput,
): Promise<MemoryUpdateGenerationResult> {
  return invoke<MemoryUpdateGenerationResult>("generate_memory_update", { input });
}

export function saveMemoryUpdate(input: SaveMemoryUpdateInput): Promise<MemoryUpdateDraft> {
  return invoke<MemoryUpdateDraft>("save_memory_update", { input });
}
