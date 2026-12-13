<script lang="ts">
  import { percent } from "#lib/utils/format";

  interface Props {
    value: number;
    max?: number;
    indeterminate?: boolean;
    label?: string;
    detail?: string;
  }
  let { value, max = 100, indeterminate = false, label, detail }: Props = $props();
  const pct = $derived(percent(value, max));
</script>

<div class="progress">
  {#if label || detail}
    <div class="progress-head">
      <span class="progress-label">{label ?? ""}</span>
      <span class="progress-detail">{detail ?? `${pct}%`}</span>
    </div>
  {/if}
  <div class="progress-track" role="progressbar" aria-valuenow={indeterminate ? undefined : pct} aria-valuemin={0} aria-valuemax={100}>
    <div class="progress-fill" class:indeterminate style:width={`${pct}%`}></div>
  </div>
</div>

<style>
  .progress {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
  }
  .progress-head {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    font-size: 12px;
  }
  .progress-label {
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .progress-detail {
    color: var(--text-3);
    flex: none;
    font-variant-numeric: tabular-nums;
  }
</style>
