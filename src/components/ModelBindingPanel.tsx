import { useEffect, useState } from "react";
import type { ApiProvider } from "../types/provider";
import type { ModelBindingModuleKey, ModelBindingView } from "../types/modelBinding";

type ModelBindingPanelProps = {
  bindings: ModelBindingView[];
  providers: ApiProvider[];
  disabled: boolean;
  onSaveBinding: (moduleKey: ModelBindingModuleKey, providerId: string) => Promise<void>;
  onClearBinding: (moduleKey: ModelBindingModuleKey) => Promise<void>;
};

export default function ModelBindingPanel({
  bindings,
  providers,
  disabled,
  onSaveBinding,
  onClearBinding,
}: ModelBindingPanelProps) {
  const enabledProviders = providers.filter((provider) => provider.enabled);

  return (
    <section className="model-binding-panel" data-ui-section="model-binding-panel">
      <div className="section-heading">
        <h2>模块模型绑定</h2>
      </div>

      {bindings.length === 0 ? (
        <p className="empty-state">模块绑定配置读取中。</p>
      ) : (
        <ul className="model-binding-list">
          {bindings.map((binding) => (
            <ModelBindingRow
              key={binding.moduleKey}
              binding={binding}
              enabledProviders={enabledProviders}
              disabled={disabled}
              onSaveBinding={onSaveBinding}
              onClearBinding={onClearBinding}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

type ModelBindingRowProps = {
  binding: ModelBindingView;
  enabledProviders: ApiProvider[];
  disabled: boolean;
  onSaveBinding: (moduleKey: ModelBindingModuleKey, providerId: string) => Promise<void>;
  onClearBinding: (moduleKey: ModelBindingModuleKey) => Promise<void>;
};

function ModelBindingRow({
  binding,
  enabledProviders,
  disabled,
  onSaveBinding,
  onClearBinding,
}: ModelBindingRowProps) {
  const [selectedProviderId, setSelectedProviderId] = useState("");

  useEffect(() => {
    const currentProviderIsSelectable = enabledProviders.some(
      (provider) => provider.id === binding.providerId,
    );
    setSelectedProviderId(currentProviderIsSelectable ? binding.providerId ?? "" : "");
  }, [binding.providerId, enabledProviders]);

  async function handleSave() {
    if (!selectedProviderId) {
      return;
    }
    await onSaveBinding(binding.moduleKey, selectedProviderId);
  }

  return (
    <li className="model-binding-row" data-binding-state={binding.state}>
      <div className="model-binding-copy">
        <strong>{binding.label}</strong>
        <span>{binding.description}</span>
        <span className="model-binding-status">{binding.message}</span>
        {binding.provider ? (
          <span className="model-binding-provider">
            当前：{binding.provider.name} / {binding.provider.model}
          </span>
        ) : null}
      </div>

      <div className="model-binding-controls">
        <select
          className="form-input"
          value={selectedProviderId}
          disabled={disabled || enabledProviders.length === 0}
          onChange={(event) => setSelectedProviderId(event.target.value)}
        >
          <option value="">选择启用的 Provider</option>
          {enabledProviders.map((provider) => (
            <option key={provider.id} value={provider.id}>
              {provider.name} / {provider.model}
            </option>
          ))}
        </select>
        <button
          className="secondary-action"
          type="button"
          disabled={disabled || !selectedProviderId}
          onClick={handleSave}
        >
          保存绑定
        </button>
        <button
          className="secondary-action"
          type="button"
          disabled={disabled || !binding.providerId}
          onClick={() => onClearBinding(binding.moduleKey)}
        >
          清空
        </button>
      </div>
    </li>
  );
}
