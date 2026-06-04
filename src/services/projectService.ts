import { invoke } from "@tauri-apps/api/core";
import type {
  CreateProjectInput,
  DeleteProjectResult,
  Project,
  UpdateProjectInput,
} from "../types/project";

export function getDataRoot(): Promise<string> {
  return invoke<string>("get_data_root");
}

export function listProjects(): Promise<Project[]> {
  return invoke<Project[]>("list_projects");
}

export function createProject(input: CreateProjectInput): Promise<Project> {
  return invoke<Project>("create_project", { input });
}

export function openProject(projectId: string): Promise<Project> {
  return invoke<Project>("open_project", { projectId });
}

export function updateProject(
  projectId: string,
  input: UpdateProjectInput,
): Promise<Project> {
  return invoke<Project>("update_project", { projectId, input });
}

export function deleteProject(projectId: string): Promise<DeleteProjectResult> {
  return invoke<DeleteProjectResult>("delete_project", { projectId });
}
