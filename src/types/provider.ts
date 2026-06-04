export type ProviderStatus = "untested" | "available" | "failed" | "disabled";

export type OutputTokenParamMode =
  | "auto"
  | "max_tokens"
  | "max_completion_tokens"
  | "none";

export type ApiProvider = {
  id: string;
  name: string;
  baseUrl: string;
  model: string;
  maxContext: number;
  maxOutput: number;
  outputTokenParamMode: OutputTokenParamMode;
  temperature: number;
  topP: number;
  timeoutSeconds: number;
  notes: string;
  enabled: boolean;
  status: ProviderStatus;
  lastTestedAt?: string | null;
  lastError?: string | null;
  hasApiKey: boolean;
  createdAt: string;
  updatedAt: string;
};

export type ApiProviderInput = {
  name: string;
  baseUrl: string;
  apiKey?: string;
  model: string;
  maxContext: number;
  maxOutput: number;
  outputTokenParamMode: OutputTokenParamMode;
  temperature: number;
  topP: number;
  timeoutSeconds: number;
  notes: string;
};

export type ProviderMutationResult = {
  provider: ApiProvider;
  warning?: string | null;
};

export type ProviderConnectionTestResult = {
  provider: ApiProvider;
  available: boolean;
  message: string;
  warning?: string | null;
};
