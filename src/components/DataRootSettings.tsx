import { useEffect, useState } from "react";
import {
  getDefaultDataRoot,
  listDataRootStatus,
  setDataRoot,
  validateDataRootPath,
} from "../services/dataRootService";
import type { DataRootValidationResult } from "../types/dataRoot";

type DataRootSettingsProps = {
  currentDataRoot: string;
  disabled?: boolean;
  onDataRootChanged: (activeDataRoot: string) => Promise<void>;
};

type LocalStatus = {
  type: "info" | "error";
  message: string;
};

const MIGRATION_CONFIRM_MESSAGE =
  "确认切换数据目录吗？系统会把当前 app.sqlite 和 projects/ 复制到新位置；旧目录不会自动删除，API Key 不会作为项目数据迁移。取消后不会修改 activeDataRoot。";

const EXISTING_DATA_CONFIRM_MESSAGE =
  "目标目录已有 app.sqlite 或 projects/。确认后将直接切换到该目录，不会自动合并或删除旧目录数据；取消后仍保持当前数据目录。继续吗？";

const SWITCH_SUCCESS_MESSAGE =
  "数据目录已切换，建议重启应用以确保所有模块使用新目录。";

function isPreviewRuntimeError(error: unknown) {
  const message = error instanceof Error ? error.message : String(error);
  return message.includes("reading 'invoke'") || message.includes("__TAURI__");
}

function formatUiError(error: unknown) {
  if (isPreviewRuntimeError(error)) {
    return "当前是浏览器预览环境，未连接 Tauri 本地后端；桌面端运行时会读取真实数据目录状态。";
  }

  const message = error instanceof Error ? error.message : String(error);
  return message;
}

export default function DataRootSettings({
  currentDataRoot,
  disabled = false,
  onDataRootChanged,
}: DataRootSettingsProps) {
  const [defaultDataRoot, setDefaultDataRoot] = useState("");
  const [bootstrapConfigPath, setBootstrapConfigPath] = useState("");
  const [newPath, setNewPath] = useState("");
  const [validation, setValidation] = useState<DataRootValidationResult | undefined>();
  const [status, setStatus] = useState<LocalStatus>({
    type: "info",
    message: "可在此查看或切换本地数据目录。",
  });
  const [isWorking, setIsWorking] = useState(false);

  useEffect(() => {
    void loadDataRootStatus();
  }, [currentDataRoot]);

  async function loadDataRootStatus() {
    try {
      const [defaultRoot, rootStatus] = await Promise.all([
        getDefaultDataRoot(),
        listDataRootStatus(),
      ]);
      setDefaultDataRoot(defaultRoot);
      setBootstrapConfigPath(rootStatus.bootstrapConfigPath);
    } catch (error) {
      const message = formatUiError(error);
      setStatus({ type: isPreviewRuntimeError(error) ? "info" : "error", message });
    }
  }

  async function handleValidate() {
    setIsWorking(true);
    try {
      const result = await validateDataRootPath(newPath);
      setValidation(result);
      setStatus({
        type: result.valid ? "info" : "error",
        message: result.message,
      });
      return result;
    } catch (error) {
      const message = formatUiError(error);
      setStatus({ type: isPreviewRuntimeError(error) ? "info" : "error", message });
      return undefined;
    } finally {
      setIsWorking(false);
    }
  }

  async function handleSwitchDataRoot() {
    setIsWorking(true);
    try {
      const result = await validateDataRootPath(newPath);
      setValidation(result);
      if (!result.valid) {
        setStatus({ type: "error", message: result.message });
        return;
      }

      if (!window.confirm(MIGRATION_CONFIRM_MESSAGE)) {
        setStatus({ type: "info", message: "已取消切换数据目录。" });
        return;
      }

      let allowExistingData = false;
      if (result.hasExistingData) {
        allowExistingData = window.confirm(EXISTING_DATA_CONFIRM_MESSAGE);
        if (!allowExistingData) {
          setStatus({ type: "info", message: "已取消切换到已有数据目录。" });
          return;
        }
      }

      const switchResult = await setDataRoot({
        newPath,
        migrateExisting: true,
        allowExistingData,
      });
      setStatus({
        type: "info",
        message: switchResult.message || SWITCH_SUCCESS_MESSAGE,
      });
      setNewPath("");
      setValidation(undefined);
      await onDataRootChanged(switchResult.activeDataRoot);
      await loadDataRootStatus();
    } catch (error) {
      const message = formatUiError(error);
      setStatus({
        type: isPreviewRuntimeError(error) ? "info" : "error",
        message: `数据目录切换失败：${message}`,
      });
    } finally {
      setIsWorking(false);
    }
  }

  const isDisabled = disabled || isWorking;

  return (
    <section className="data-root-settings" data-ui-section="data-root-settings">
      <div className="section-heading">
        <h2>数据目录设置</h2>
      </div>
      <p className="section-note">
        切换数据目录会复制当前 app.sqlite 和 projects/ 到新位置，旧目录不会自动删除。
      </p>

      <dl className="data-root-paths">
        <div>
          <dt>当前数据目录</dt>
          <dd>{currentDataRoot || "读取中..."}</dd>
        </div>
        <div>
          <dt>默认数据目录</dt>
          <dd>{defaultDataRoot || "读取中..."}</dd>
        </div>
        <div>
          <dt>启动配置文件</dt>
          <dd>{bootstrapConfigPath || "读取中..."}</dd>
        </div>
      </dl>

      <div className="form-row">
        <label className="form-label" htmlFor="data-root-new-path">
          新数据目录
        </label>
        <input
          className="form-input"
          id="data-root-new-path"
          value={newPath}
          disabled={isDisabled}
          placeholder="请输入本地绝对路径"
          onChange={(event) => {
            setNewPath(event.target.value);
            setValidation(undefined);
          }}
        />
        <p className="form-help">
          初版使用手动路径输入。目录不能是系统根目录、当前数据目录或当前 projects/ 下的项目目录。
        </p>
      </div>

      <div className="data-root-actions">
        <button
          className="secondary-action"
          type="button"
          disabled={isDisabled || !newPath.trim()}
          onClick={() => void handleValidate()}
        >
          校验路径
        </button>
        <button
          className="primary-action"
          type="button"
          disabled={isDisabled || !newPath.trim()}
          onClick={() => void handleSwitchDataRoot()}
        >
          {isWorking ? "处理中..." : "修改数据目录"}
        </button>
      </div>

      {validation ? (
        <dl className="data-root-validation">
          <div>
            <dt>校验结果</dt>
            <dd>{validation.message}</dd>
          </div>
          <div>
            <dt>目标路径</dt>
            <dd>{validation.path}</dd>
          </div>
          <div>
            <dt>已有数据</dt>
            <dd>{validation.hasExistingData ? "是，需要二次确认" : "否"}</dd>
          </div>
        </dl>
      ) : null}

      <div className="local-status-line" data-status={status.type}>
        {status.message}
      </div>
    </section>
  );
}
