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

export interface McpFrame {
  id?: number;
  error?: { message?: string; code?: number };
  result?: { content?: Array<{ text?: string }> };
  [key: string]: unknown;
}

/** 按 MCP stdio 规范生成换行分隔 JSON 帧。JSON.stringify 不会产生内嵌换行。 */
export function frameMessage(value: unknown): string {
  return `${JSON.stringify(value)}\n`;
}

/** 解析换行分隔 JSON 帧；坏行显式报错，不再静默丢弃。 */
export function parseFrames(output: string): McpFrame[] {
  const messages: McpFrame[] = [];
  const lines = output.split(/\r?\n/);
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if (!line.trim()) {
      continue;
    }
    try {
      messages.push(JSON.parse(line) as McpFrame);
    } catch (error) {
      const detail = error instanceof Error ? error.message : String(error);
      throw new Error(`MCP 响应第 ${index + 1} 行不是合法 JSON: ${detail}`);
    }
  }
  return messages;
}
