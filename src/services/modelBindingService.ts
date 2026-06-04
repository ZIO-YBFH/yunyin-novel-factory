import { invoke } from "@tauri-apps/api/core";
import type {
  ModelBinding,
  ModelBindingModule,
  ModelBindingModuleKey,
  ModelBindingView,
  SanitizedBindingProvider,
} from "../types/modelBinding";

export function listModelBindingModules(): Promise<ModelBindingModule[]> {
  return invoke<ModelBindingModule[]>("list_model_binding_modules");
}

export function listModelBindings(): Promise<ModelBindingView[]> {
  return invoke<ModelBindingView[]>("list_model_bindings");
}

export function saveModelBinding(
  moduleKey: ModelBindingModuleKey,
  providerId: string,
): Promise<ModelBinding> {
  return invoke<ModelBinding>("save_model_binding", { moduleKey, providerId });
}

export function clearModelBinding(moduleKey: ModelBindingModuleKey): Promise<void> {
  return invoke<void>("clear_model_binding", { moduleKey });
}

export function resolveModelBinding(
  moduleKey: ModelBindingModuleKey,
): Promise<SanitizedBindingProvider> {
  return invoke<SanitizedBindingProvider>("resolve_model_binding", { moduleKey });
}
