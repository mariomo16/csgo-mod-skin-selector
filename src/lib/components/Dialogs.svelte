<script lang="ts">
  import { TriangleAlert } from "@lucide/svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import { dialogs } from "#lib/stores/dialogs.svelte";

  let promptValue = $state("");

  $effect(() => {
    if (dialogs.promptRequest) {
      promptValue = dialogs.promptRequest.defaultValue ?? "";
    }
  });

  const confirmRequest = $derived(dialogs.confirmRequest);
  const promptRequest = $derived(dialogs.promptRequest);
  const promptMatches = $derived(
    !promptRequest?.requiredText || promptValue === promptRequest.requiredText,
  );

  function submitPrompt() {
    const trimmed = promptValue.trim();
    if (!trimmed || !promptMatches) return;
    dialogs.resolvePrompt(trimmed);
  }
</script>

<Dialog
  open={!!confirmRequest}
  title={confirmRequest?.title ?? ""}
  onclose={() => dialogs.resolveConfirm(false)}
>
  {#if confirmRequest}
    <p class="dlg-msg">{confirmRequest.message}</p>
    {#if confirmRequest.warn}
      <p class="dlg-warn"><TriangleAlert size={13} /> {confirmRequest.warn}</p>
    {/if}
    <div class="dlg-actions">
      <button class="btn" onclick={() => dialogs.resolveConfirm(false)}>
        {confirmRequest.cancelLabel ?? "Cancel"}
      </button>
      <button
        class={["btn", { "btn-danger": confirmRequest.danger, "btn-primary": !confirmRequest.danger }]}
        onclick={() => dialogs.resolveConfirm(true)}
      >
        {confirmRequest.confirmLabel ?? "Continue"}
      </button>
    </div>
  {/if}
</Dialog>

<Dialog
  open={!!promptRequest}
  title={promptRequest?.title ?? ""}
  onclose={() => dialogs.resolvePrompt(null)}
>
  {#if promptRequest}
    {#if promptRequest.message}<p class="dlg-msg">{promptRequest.message}</p>{/if}
    <input
      class="input prompt-input"
      bind:value={promptValue}
      placeholder={promptRequest.placeholder ?? ""}
      maxlength={promptRequest.maxLength ?? 48}
      onkeydown={(e) => {
        if (e.key === "Enter") submitPrompt();
      }}
    />
    <div class="dlg-actions">
      <button class="btn" onclick={() => dialogs.resolvePrompt(null)}>Cancel</button>
      <button
        class="btn btn-primary"
        disabled={!promptValue.trim() || !promptMatches}
        onclick={submitPrompt}
      >
        {promptRequest.confirmLabel ?? "Save"}
      </button>
    </div>
  {/if}
</Dialog>

<style>
  .dlg-msg {
    color: var(--text-2);
    font-size: 13.5px;
    line-height: 1.6;
  }
  .dlg-warn {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    margin-top: 14px;
    padding: 12px 14px;
    border-radius: 16px;
    background: var(--warn-soft);
    border: 0;
    color: var(--warn);
    font-size: 13px;
    line-height: 1.5;
  }
  .dlg-warn :global(svg) {
    flex: none;
    margin-top: 2px;
  }
  .dlg-actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 24px;
  }
  .prompt-input {
    width: 100%;
    height: 46px;
    margin-top: 16px;
    padding: 0 16px;
    font-size: 14px;
    border-radius: var(--radius-full);
    background: var(--surface-container-highest);
  }
</style>
