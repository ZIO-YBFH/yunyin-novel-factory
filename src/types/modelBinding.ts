import type { ApiProvider, ProviderStatus } from "./provider";

export type ModelBindingModuleKey =
  | "novel_positioning"
  | "setting_generation"
  | "outline_generation"
  | "single_chapter_writing"
  | "continuous_writing"
  | "chapter_review"
  | "memory_update"
  | "summary_compression"
  | "rewrite_polish";

export type BindingViewState =
  | "unbound"
  | "bound"
  | "providerDisabled"
  | "providerMissing";

export type ModelBindingModule = {
  moduleKey: ModelBindingModuleKey;
  label: string;
  description: string;
};

export type ModelBinding = {
  moduleKey: ModelBindingModuleKey;
  providerId?: string | null;
  createdAt: string;
  updatedAt: string;
};

export type SanitizedBindingProvider = Pick<
  ApiProvider,
  | "name"
  | "baseUrl"
  | "model"
  | "maxContext"
  | "maxOutput"
  | "outputTokenParamMode"
  | "temperature"
  | "topP"
  | "timeoutSeconds"
  | "enabled"
  | "hasApiKey"
> & {
  providerId: string;
  status: ProviderStatus;
};

export type ModelBindingView = {
  moduleKey: ModelBindingModuleKey;
  label: string;
  description: string;
  providerId?: string | null;
  provider?: SanitizedBindingProvider | null;
  state: BindingViewState;
  message: string;
};
