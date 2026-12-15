<script lang="ts">
  import { onMount } from "svelte";
  import { mcpApi, type McpStatus } from "../../lib/mcpApi";
  import AiProviderCard from "./AiProviderCard.svelte";

  let status = $state<McpStatus | null>(null);
  let port = $state(4243);
  let showKey = $state(false);
  let busy = $state(false);
  let copied = $state<string | null>(null);
  let clientTab = $state<"json" | "cli" | "toml">("json");
  let errMsg = $state<string | null>(null);

  async function refresh() {
    try {
      const st = await mcpApi.getStatus();
      status = st;
      port = st.port;
      errMsg = null;
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  onMount(() => {
    void refresh();
    let unlisten: (() => void) | undefined;
    void mcpApi.onActivity(() => void refresh()).then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });

  async function apply(patch: { enabled?: boolean; port?: number; allowLiveControl?: boolean; allowLan?: boolean }) {
    if (!status) return;
    busy = true;
    errMsg = null;
    try {
      const next = await mcpApi.updateConfig({
        enabled: patch.enabled ?? status.enabled,
        port: Math.max(1024, Math.min(65535, Number(patch.port ?? port) || 4243)),
        allowLiveControl: patch.allowLiveControl ?? status.allowLiveControl,
        allowLan: patch.allowLan ?? status.allowLan,
      });
      status = next;
      port = next.port;
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function regenKey() {
    busy = true;
    try {
      status = await mcpApi.regenerateToken();
    } finally {
      busy = false;
    }
  }

  async function copyText(key: string, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      copied = key;
      setTimeout(() => { if (copied === key) copied = null; }, 1600);
    } catch {}
  }

  let snippet = $derived.by(() => {
    const url = (status?.allowLan && status.lanUrls[0]) ? status.lanUrls[0] : (status?.url ?? `http://localhost:${port}/mcp`);
    const key = status?.bearerToken ?? "<KEY>";
    if (clientTab === "cli") {
      return `claude mcp add --transport http lumina ${url} --header "Authorization: Bearer ${key}"`;
    }
    if (clientTab === "toml") {
      return `[mcp_servers.lumina]\nurl = "${url}"\nhttp_headers = { Authorization = "Bearer ${key}" }`;
    }
    return JSON.stringify(
      { mcpServers: { lumina: { httpUrl: url, headers: { Authorization: `Bearer ${key}` } } } },
      null,
      2,
    );
  });
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>AI Provider &amp; Built-in MCP Server</h3>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>AI Provider (OpenAI / Gemini / Custom)</div>
    <AiProviderCard />
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#8b5cf6"></span>Local MCP Server</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">
            Enable Local MCP Server
            {#if status?.running}
              <span class="srv-pill on">LISTENING • :{status.port}</span>
            {:else if status?.enabled}
              <span class="srv-pill warn">ERROR</span>
            {:else}
              <span class="srv-pill">DISABLED</span>
            {/if}
          </div>

        </div>
        <label class="stg-switch" aria-label="Enable Local MCP Server">
          <input type="checkbox" checked={status?.enabled ?? false} disabled={busy || !status} onchange={(e) => void apply({ enabled: e.currentTarget.checked })} />
          <span class="stg-track"></span>
        </label>
      </div>

      {#if status}
        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Endpoint &amp; Port</div>
            <div class="stg-sub">
              <code class="mono">{status.url}</code>
              {#if status.allowLan && status.lanUrls.length > 0}
                {#each status.lanUrls as lanUrl (lanUrl)}
                  <span> · </span><code class="mono">{lanUrl}</code>
                {/each}
              {/if}
            </div>
          </div>
          <div class="stg-ctrl">
            <input class="port-in tabular" type="number" min="1024" max="65535" bind:value={port} />
            <button class="btn" disabled={busy || port === status.port} onclick={() => void apply({ port })}>Apply</button>
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Access Key</div>
          </div>
          <div class="stg-ctrl">
            <input class="tok-in mono" type={showKey ? "text" : "password"} readonly value={status.bearerToken} />
            <button class="btn btn-compact" onclick={() => (showKey = !showKey)}>{showKey ? "Hide" : "Show"}</button>
            <button class="btn btn-compact" onclick={() => void copyText("tok", status?.bearerToken ?? "")}>{copied === "tok" ? "Copied" : "Copy"}</button>
            <button class="btn btn-compact" disabled={busy} onclick={() => void regenKey()}>Regenerate</button>
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Allow AI to control Live Output</div>
          </div>
          <label class="stg-switch" aria-label="Allow AI to control Live Output">
            <input type="checkbox" checked={status.allowLiveControl} disabled={busy} onchange={(e) => void apply({ allowLiveControl: e.currentTarget.checked })} />
            <span class="stg-track"></span>
          </label>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Allow LAN access (0.0.0.0)</div>
            <div class="stg-sub">Accept MCP connections from other devices on your local network (Bearer token still required)</div>
          </div>
          <label class="stg-switch" aria-label="Allow LAN access">
            <input type="checkbox" checked={status.allowLan} disabled={busy} onchange={(e) => void apply({ allowLan: e.currentTarget.checked })} />
            <span class="stg-track"></span>
          </label>
        </div>

        {#if errMsg || status.error}
          <div class="stg-row"><div class="err-txt">{errMsg ?? status.error}</div></div>
        {/if}

        {#if status.lastActivity}
          <div class="stg-row"><div class="act-txt">Last AI activity: <strong>{status.lastActivity}</strong></div></div>
        {/if}
      {/if}
    </div>
  </div>

  {#if status}
    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Client Config</div>
      <div class="stg-group clip-box">
        <div class="tab-row">
          <button type="button" class="ctab" class:active={clientTab === "json"} onclick={() => (clientTab = "json")}>Gemini CLI (JSON)</button>
          <button type="button" class="ctab" class:active={clientTab === "cli"} onclick={() => (clientTab = "cli")}>Claude Code</button>
          <button type="button" class="ctab" class:active={clientTab === "toml"} onclick={() => (clientTab = "toml")}>Codex (TOML)</button>
          <button type="button" class="btn btn-compact copy-right" onclick={() => void copyText("snip", snippet)}>
            {copied === "snip" ? "Copied!" : "Copy Config"}
          </button>
        </div>
        <pre class="code-box mono">{snippet}</pre>
      </div>
    </div>

    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>Available Tools ({status.prepToolCount} Prep + {status.liveToolCount} Live)</div>
      <div class="tool-grid">
        <span class="tchip">Songs (list / get / upsert)</span>
        <span class="tchip">Bible TB (search / add to schedule)</span>
        <span class="tchip">Batch Schedule Builder &amp; Auto-BG</span>
        <span class="tchip">Live Status &amp; Output Control</span>
        <span class="tchip">Presentation &amp; Motion FX</span>
        <span class="tchip">Templates &amp; Media Backgrounds</span>
        <span class="tchip">Screens &amp; Overlay Props</span>
      </div>
    </div>
  {/if}
</div>

<style>
  .stg-title { display: flex; align-items: center; gap: 8px; }
  .srv-pill { font-family: var(--font-mono); font-size: 9px; font-weight: 700; letter-spacing: 0.05em; padding: 1px 6px; border-radius: 4px; background: var(--bg-well); border: 1px solid var(--border-strong); color: var(--text-muted); }
  .srv-pill.on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .srv-pill.warn { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .port-in { width: 76px; height: 28px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; }
  .tok-in { width: 170px; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .mono { font-family: var(--font-mono); }
  .err-txt { font-size: 11.5px; color: #f87171; }
  .act-txt { font-size: 11.5px; color: var(--text-secondary); }
  .clip-box { padding: 10px 12px; display: flex; flex-direction: column; gap: 8px; }
  .tab-row { display: flex; align-items: center; gap: 4px; }
  .ctab { height: 24px; padding: 0 10px; border: 1px solid var(--border-hairline); border-radius: 5px; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 500; cursor: pointer; }
  .ctab.active { background: var(--bg-row-selected); border-color: var(--badge-blue-border); color: var(--text-primary); font-weight: 600; }
  .copy-right { margin-left: auto; }
  .code-box { margin: 0; padding: 10px 12px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); color: var(--text-primary); font-size: 11px; line-height: 1.45; overflow-x: auto; user-select: text; -webkit-user-select: text; }
  .tool-grid { display: flex; flex-wrap: wrap; gap: 6px; }
  .tchip { font-size: 11px; padding: 4px 9px; border-radius: 5px; border: 1px solid var(--border-hairline); background: var(--bg-elevated); color: var(--text-secondary); }
</style>
