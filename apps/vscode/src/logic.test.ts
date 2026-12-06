import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { frameMessage, parseFrames, permissionEnabled, permissionLabel, secretKey } from "./logic";

describe("permissionLabel", () => {
  it("返回中文显示文案", () => {
    assert.equal(permissionLabel(true), "已允许");
    assert.equal(permissionLabel(false), "未允许");
  });
});

describe("permissionEnabled", () => {
  const base = { allow_model_call: false, allow_network: false, allow_docs_apply: false };

  it("docs 开关与 allow_docs_apply 反向显示", () => {
    assert.equal(permissionEnabled("docs", base), true);
    assert.equal(permissionEnabled("docs", { ...base, allow_docs_apply: true }), false);
  });

  it("model 需要调用与联网同时允许才显示为已允许", () => {
    assert.equal(permissionEnabled("model", base), true);
    assert.equal(permissionEnabled("model", { ...base, allow_model_call: true }), true);
    assert.equal(permissionEnabled("model", { ...base, allow_model_call: true, allow_network: true }), false);
  });

  it("未知动作一律返回 false", () => {
    assert.equal(permissionEnabled("unknown", base), false);
  });
});

describe("secretKey", () => {
  it("对 workspaceRoot 做 URL 编码，避免路径分隔符污染键名", () => {
    const key = secretKey({
      workspaceRoot: "D:\\Git\\my project",
      providerName: "openai",
      apiKeyEnv: "OPENAI_API_KEY",
    });
    assert.equal(key, "cyclaw.model.D%3A%5CGit%5Cmy%20project.openai");
  });

  it("不同 provider 生成不同的键", () => {
    const binding = { workspaceRoot: "/repo", providerName: "a", apiKeyEnv: "K" };
    assert.notEqual(secretKey(binding), secretKey({ ...binding, providerName: "b" }));
  });
});

describe("MCP 换行分隔帧", () => {
  it("frameMessage 输出规范换行分隔 JSON，不产生 Content-Length 帧头", () => {
    const frame = frameMessage({ jsonrpc: "2.0", id: 1, method: "initialize" });
    assert.ok(frame.endsWith("\n"));
    assert.ok(!frame.includes("Content-Length"));
    assert.ok(frame.includes("initialize"));
  });

  it("三帧且含中文时按顺序完整解析，不出现 Extra data", () => {
    const output = [
      { jsonrpc: "2.0", id: 1, result: { content: [{ text: "初始化完成" }] } },
      { jsonrpc: "2.0", id: 2, result: { content: [{ text: "退款处理中状态不得重复进入" }] } },
      { jsonrpc: "2.0", id: 3, result: { content: [{ text: "完成" }] } },
    ]
      .map(frameMessage)
      .join("");

    const frames = parseFrames(output);
    assert.equal(frames.length, 3);
    assert.deepEqual(
      frames.map((frame) => frame.id),
      [1, 2, 3]
    );
    assert.equal(frames[1].result?.content?.[0]?.text, "退款处理中状态不得重复进入");
  });

  it("坏行显式报错并带行号", () => {
    assert.throws(() => parseFrames('{"id":1}\n这不是 JSON\n'), /第 2 行/);
  });
});
