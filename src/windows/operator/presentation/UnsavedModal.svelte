<script lang="ts">
  import Icon from "../../../components/ui/Icon.svelte";

  interface Props {
    title: string;
    onDiscard: () => void;
    onCancel: () => void;
    onSaveAndClose: () => void;
  }

  let { title, onDiscard, onCancel, onSaveAndClose }: Props = $props();
</script>

<div class="modal-backdrop" role="presentation" onclick={onCancel}>
  <div class="unsaved-modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onCancel(); }}>
    <div class="u-head"><Icon name="alert-triangle" size={16} /><span>Unsaved Changes</span></div>
    <p class="u-msg">You have unsaved edits in <strong>{title || "this presentation"}</strong>. Save before closing?</p>
    <div class="u-acts">
      <button type="button" class="btn" onclick={onDiscard}>Discard</button>
      <button type="button" class="btn" onclick={onCancel}>Cancel</button>
      <button type="button" class="btn u-save" onclick={onSaveAndClose}>Save &amp; Close</button>
    </div>
  </div>
</div>

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 130; background: rgba(0, 0, 0, 0.65); display: flex; align-items: center; justify-content: center; }
  .unsaved-modal { width: min(380px, 92vw); padding: 14px; border-radius: 8px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 20px 44px rgba(0,0,0,0.6); display: flex; flex-direction: column; gap: 10px; }
  .u-head { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 600; color: #fbbf24; }
  .u-msg { margin: 0; font-size: 12px; color: var(--text-secondary); line-height: 1.45; }
  .u-acts { display: flex; justify-content: flex-end; gap: 6px; }
  .u-save { border-color: var(--accent-preview); background: rgba(59, 130, 246, 0.25); color: #dbeafe; }
</style>
