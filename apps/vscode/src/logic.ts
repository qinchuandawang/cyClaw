// 无 VS Code API 依赖的纯逻辑，便于单元测试。
// 类型使用结构化定义，避免把 interface 从 extension.ts 搬来搬去。

export interface PermissionFlags {
  allow_model_call: boolean;
  allow_network: boolean;
  allow_docs_apply: boolean;
}

export interface ModelSecretBinding {
  workspaceRoot: string;
  providerName: string;
  apiKeyEnv: string;
}

/** 返回 UI 上权限开关的显示文案。 */
export function permissionLabel(enabled: boolean): string {
  return enabled ? "已允许" : "未允许";
}

/** 判断某个权限动作当前是否处于"已允许"状态（注意 docs/model 是反向显示）。 */
export function permissionEnabled(action: string, permissions: PermissionFlags): boolean {
  switch (action) {
    case "docs": return !permissions.allow_docs_apply;
    case "model": return !(permissions.allow_model_call && permissions.allow_network);
    default: return false;
  }
}

/** 生成模型 API Key 在 SecretStorage 中的键名。 */
export function secretKey(binding: ModelSecretBinding): string {
  return `cyclaw.model.${encodeURIComponent(binding.workspaceRoot)}.${binding.providerName}`;
}
