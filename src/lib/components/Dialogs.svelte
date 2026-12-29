<script lang="ts">
  import { TriangleAlert } from '@lucide/svelte';
  import Dialog from '#lib/components/Dialog.svelte';
  import { dialogs } from '#lib/stores/dialogs.svelte';

  let promptValue = $state('');

  $effect(() => {
    if (dialogs.promptRequest) {
      promptValue = dialogs.promptRequest.defaultValue ?? '';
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
  title={confirmRequest?.title ?? ''}
  onclose={() => dialogs.resolveConfirm(false)}
>
  {#if confirmRequest}
    <p class="dlg-msg">{confirmRequest.message}</p>
    {#if confirmRequest.warn}
      <p class="dlg-warn"><TriangleAlert size={13} /> {confirmRequest.warn}</p>
    {/if}
    <div class="dlg-actions">
      <button class="btn" onclick={() => dialogs.resolveConfirm(false)}>
        {confirmRequest.cancelLabel ?? 'Cancel'}
      </button>
      <button
        class={[
          'btn',
          { 'btn-danger': confirmRequest.danger, 'btn-primary': !confirmRequest.danger },
        ]}
        onclick={() => dialogs.resolveConfirm(true)}
      >
        {confirmRequest.confirmLabel ?? 'Continue'}
      </button>
    </div>
  {/if}
</Dialog>

<Dialog
  open={!!promptRequest}
  title={promptRequest?.title ?? ''}
  onclose={() => dialogs.resolvePrompt(null)}
>
  {#if promptRequest}
    {#if promptRequest.message}<p class="dlg-msg">{promptRequest.message}</p>{/if}
    <input
      class="input prompt-input"
      bind:value={promptValue}
      placeholder={promptRequest.placeholder ?? ''}
      maxlength={promptRequest.maxLength ?? 48}
      onkeydown={(e) => {
        if (e.key === 'Enter') submitPrompt();
      }}
    />
    <div class="dlg-actions">
      <button class="btn" onclick={() => dialogs.resolvePrompt(null)}>Cancel</button>
      <button
        class="btn btn-primary"
        disabled={!promptValue.trim() || !promptMatches}
        onclick={submitPrompt}
      >
        {promptRequest.confirmLabel ?? 'Save'}
      </button>
    </div>
  {/if}
</Dialog>

<style>
  .dlg-msg {
    color: var(--text-2);
    font-size: 13.5px;
    line-height: 1.55;
  }
  .dlg-warn {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 10px;
    padding: 9px 12px;
    border-radius: 8px;
    background: var(--warn-soft);
    border: 1px solid color-mix(in srgb, var(--warn) 35%, transparent);
    color: var(--warn);
    font-size: 12.5px;
  }
  .dlg-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 18px;
  }
  .prompt-input {
    width: 100%;
    margin-top: 12px;
  }
</style>
