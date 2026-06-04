import { invoke } from "@tauri-apps/api/core";
import type {
  ApiProvider,
  ApiProviderInput,
  ProviderConnectionTestResult,
  ProviderMutationResult,
} from "../types/provider";

export function listApiProviders(): Promise<ApiProvider[]> {
  return invoke<ApiProvider[]>("list_api_providers");
}

export function createApiProvider(input: ApiProviderInput): Promise<ProviderMutationResult> {
  return invoke<ProviderMutationResult>("create_api_provider", { input });
}

export function updateApiProvider(
  providerId: string,
  input: ApiProviderInput,
): Promise<ProviderMutationResult> {
  return invoke<ProviderMutationResult>("update_api_provider", { providerId, input });
}

export function deleteApiProvider(providerId: string): Promise<void> {
  return invoke<void>("delete_api_provider", { providerId });
}

export function setApiProviderEnabled(
  providerId: string,
  enabled: boolean,
): Promise<ApiProvider> {
  return invoke<ApiProvider>("set_api_provider_enabled", { providerId, enabled });
}

export function testApiProviderConnection(
  providerId: string,
): Promise<ProviderConnectionTestResult> {
  return invoke<ProviderConnectionTestResult>("test_api_provider_connection", { providerId });
}

export function testApiProviderChatCompletion(
  providerId: string,
): Promise<ProviderConnectionTestResult> {
  return invoke<ProviderConnectionTestResult>("test_api_provider_chat_completion", { providerId });
}
