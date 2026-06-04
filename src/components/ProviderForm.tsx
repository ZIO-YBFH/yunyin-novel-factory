import { FormEvent, useEffect, useState } from "react";
import type { ApiProvider, ApiProviderInput, OutputTokenParamMode } from "../types/provider";

type ProviderFormProps = {
  provider?: ApiProvider;
  disabled: boolean;
  onSubmit: (providerId: string | undefined, input: ApiProviderInput) => Promise<void>;
  onNewProvider: () => void;
};

export default function ProviderForm({
  provider,
  disabled,
  onSubmit,
  onNewProvider,
}: ProviderFormProps) {
  const [name, setName] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [showApiKey, setShowApiKey] = useState(false);
  const [model, setModel] = useState("");
  const [maxContext, setMaxContext] = useState(128000);
  const [maxOutput, setMaxOutput] = useState(4096);
  const [outputTokenParamMode, setOutputTokenParamMode] =
    useState<OutputTokenParamMode>("auto");
  const [temperature, setTemperature] = useState(0.7);
  const [topP, setTopP] = useState(1);
  const [timeoutSeconds, setTimeoutSeconds] = useState(30);
  const [notes, setNotes] = useState("");

  useEffect(() => {
    setName(provider?.name ?? "");
    setBaseUrl(provider?.baseUrl ?? "");
    setApiKey("");
    setShowApiKey(false);
    setModel(provider?.model ?? "");
    setMaxContext(provider?.maxContext ?? 128000);
    setMaxOutput(provider?.maxOutput ?? 4096);
    setOutputTokenParamMode(provider?.outputTokenParamMode ?? "auto");
    setTemperature(provider?.temperature ?? 0.7);
    setTopP(provider?.topP ?? 1);
    setTimeoutSeconds(provider?.timeoutSeconds ?? 30);
    setNotes(provider?.notes ?? "");
  }, [provider]);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await onSubmit(provider?.id, {
      name,
      baseUrl,
      apiKey: apiKey.trim() ? apiKey : undefined,
      model,
      maxContext,
      maxOutput,
      outputTokenParamMode,
      temperature,
      topP,
      timeoutSeconds,
      notes,
    });
    setApiKey("");
    setShowApiKey(false);
  }

  return (
    <section className="provider-form-panel" data-ui-section="provider-form">
      <div className="section-heading">
        <h2>{provider ? "编辑 Provider" : "新增 Provider"}</h2>
        <button className="secondary-action" type="button" disabled={disabled} onClick={onNewProvider}>
          新建
        </button>
      </div>

      <form className="provider-form" onSubmit={handleSubmit}>
        <div className="form-row">
          <label className="form-label" htmlFor="provider-name">
            Provider 名称
          </label>
          <input
            id="provider-name"
            className="form-input"
            value={name}
            onChange={(event) => setName(event.target.value)}
            disabled={disabled}
            required
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="provider-base-url">
            Base URL
          </label>
          <input
            id="provider-base-url"
            className="form-input"
            placeholder="https://api.openai.com/v1"
            value={baseUrl}
            onChange={(event) => setBaseUrl(event.target.value)}
            disabled={disabled}
            required
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="provider-api-key">
            API Key
          </label>
          <div className="secret-input-row">
            <input
              id="provider-api-key"
              className="form-input"
              type={showApiKey ? "text" : "password"}
              placeholder={provider?.hasApiKey ? "已保存；留空表示不更换" : "请输入 API Key"}
              value={apiKey}
              onChange={(event) => setApiKey(event.target.value)}
              disabled={disabled}
              autoComplete="off"
            />
            <button
              className="secondary-action"
              type="button"
              disabled={disabled || !apiKey}
              onClick={() => setShowApiKey((value) => !value)}
            >
              {showApiKey ? "隐藏" : "显示"}
            </button>
          </div>
        </div>

        <div className="form-grid">
          <div className="form-row">
            <label className="form-label" htmlFor="provider-model">
              模型名
            </label>
            <input
              id="provider-model"
              className="form-input"
              value={model}
              onChange={(event) => setModel(event.target.value)}
              disabled={disabled}
              required
            />
          </div>

          <NumberField
            id="provider-max-context"
            label="最大上下文"
            value={maxContext}
            min={1}
            disabled={disabled}
            onChange={setMaxContext}
          />
          <NumberField
            id="provider-max-output"
            label="最大输出"
            value={maxOutput}
            min={1}
            disabled={disabled}
            onChange={setMaxOutput}
          />
          <div className="form-row provider-token-param-mode">
            <label className="form-label" htmlFor="provider-output-token-param-mode">
              输出 token 参数模式
            </label>
            <select
              id="provider-output-token-param-mode"
              className="form-input"
              value={outputTokenParamMode}
              onChange={(event) =>
                setOutputTokenParamMode(event.target.value as OutputTokenParamMode)
              }
              disabled={disabled}
            >
              <option value="auto">自动兼容</option>
              <option value="max_tokens">max_tokens</option>
              <option value="max_completion_tokens">max_completion_tokens</option>
              <option value="none">不发送</option>
            </select>
            <p className="form-help">
              不同 OpenAI 兼容服务对输出 token 参数支持不同。如果生成返回 400/422/504，可尝试切换为
              max_completion_tokens 或不发送。
            </p>
          </div>
          <NumberField
            id="provider-temperature"
            label="temperature"
            value={temperature}
            min={0}
            max={2}
            step={0.1}
            disabled={disabled}
            onChange={setTemperature}
          />
          <NumberField
            id="provider-top-p"
            label="top_p"
            value={topP}
            min={0}
            max={1}
            step={0.1}
            disabled={disabled}
            onChange={setTopP}
          />
          <NumberField
            id="provider-timeout"
            label="timeout 秒"
            value={timeoutSeconds}
            min={1}
            disabled={disabled}
            onChange={setTimeoutSeconds}
          />
        </div>

        <div className="form-row">
          <label className="form-label" htmlFor="provider-notes">
            备注
          </label>
          <textarea
            id="provider-notes"
            className="form-textarea"
            value={notes}
            onChange={(event) => setNotes(event.target.value)}
            disabled={disabled}
            rows={3}
          />
        </div>

        <button className="primary-action" type="submit" disabled={disabled || !name.trim() || !baseUrl.trim()}>
          保存 Provider
        </button>
      </form>
    </section>
  );
}

type NumberFieldProps = {
  id: string;
  label: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  disabled: boolean;
  onChange: (value: number) => void;
};

function NumberField({ id, label, value, min, max, step, disabled, onChange }: NumberFieldProps) {
  return (
    <div className="form-row">
      <label className="form-label" htmlFor={id}>
        {label}
      </label>
      <input
        id={id}
        className="form-input"
        type="number"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
        disabled={disabled}
      />
    </div>
  );
}
