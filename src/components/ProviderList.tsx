import type { ApiProvider } from "../types/provider";

type ProviderListProps = {
  providers: ApiProvider[];
  activeProviderId?: string;
  disabled: boolean;
  onSelectProvider: (provider: ApiProvider) => void;
  onToggleProvider: (provider: ApiProvider) => Promise<void>;
  onDeleteProvider: (provider: ApiProvider) => Promise<void>;
  onTestProvider: (provider: ApiProvider) => Promise<void>;
  onDiagnoseChatProvider: (provider: ApiProvider) => Promise<void>;
};

export default function ProviderList({
  providers,
  activeProviderId,
  disabled,
  onSelectProvider,
  onToggleProvider,
  onDeleteProvider,
  onTestProvider,
  onDiagnoseChatProvider,
}: ProviderListProps) {
  return (
    <section className="provider-list-panel" data-ui-section="provider-list">
      <div className="section-heading">
        <h2>API Provider</h2>
        <span className="project-count">{providers.length}</span>
      </div>
      <p className="section-note">
        测试连接会先探测 /models；失败后自动轻量测试 /chat/completions。聊天接口测试会产生极少量 token 消耗。
      </p>

      {providers.length === 0 ? (
        <p className="empty-state">暂无 API Provider。</p>
      ) : (
        <ul className="provider-list">
          {providers.map((provider) => (
            <li className="provider-list-item" key={provider.id}>
              <button
                className="provider-summary-button"
                data-active={provider.id === activeProviderId}
                disabled={disabled}
                type="button"
                onClick={() => onSelectProvider(provider)}
              >
                <span className="provider-name">{provider.name}</span>
                <span className="provider-meta">{provider.model || "未设置模型"}</span>
                <span className="provider-meta">{provider.baseUrl}</span>
                <span className="provider-status" data-provider-status={provider.status}>
                  {providerStatusLabel(provider)}
                </span>
              </button>

              <div className="provider-row-actions">
                <button
                  className="secondary-action"
                  type="button"
                  disabled={disabled}
                  onClick={() => onTestProvider(provider)}
                >
                  测试连接
                </button>
                <button
                  className="secondary-action"
                  type="button"
                  disabled={disabled}
                  onClick={() => onDiagnoseChatProvider(provider)}
                >
                  极简聊天诊断
                </button>
                <button
                  className="secondary-action"
                  type="button"
                  disabled={disabled}
                  onClick={() => onToggleProvider(provider)}
                >
                  {provider.enabled ? "禁用" : "启用"}
                </button>
                <button
                  className="secondary-action danger-action"
                  type="button"
                  disabled={disabled}
                  onClick={() => onDeleteProvider(provider)}
                >
                  删除
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function providerStatusLabel(provider: ApiProvider) {
  if (!provider.enabled) {
    return "已禁用";
  }
  if (provider.status === "available") {
    return "可用";
  }
  if (provider.status === "failed") {
    return provider.lastError ? `失败：${provider.lastError}` : "测试失败";
  }
  return provider.hasApiKey ? "未测试" : "缺少 API Key";
}
