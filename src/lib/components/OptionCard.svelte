<script lang="ts">
  import { Check, Heart } from '@lucide/svelte';
  import { rarityColor } from '#lib/data/rarities';

  interface Props {
    title: string;
    subtitle?: string;
    image?: string | null;
    imageFit?: 'contain' | 'cover';
    selected?: boolean;
    badge?: string;
    rarity?: string | null;
    favorite?: boolean;
    showFavorite?: boolean;
    showName?: boolean;
    index?: number;
    onselect?: () => void;
    onfavorite?: () => void;
  }
  let {
    title,
    subtitle,
    image = null,
    imageFit = 'contain',
    selected = false,
    badge,
    rarity = null,
    favorite = false,
    showFavorite = false,
    showName = true,
    index = 0,
    onselect,
    onfavorite,
  }: Props = $props();

  let failed = $state(false);
  $effect(() => {
    void image;
    failed = false;
  });
  const src = $derived(image && !failed ? image : null);
</script>

<div
  class={['option-card', { selected }]}
  style:--rarity={rarityColor(rarity)}
  style:animation-delay={`${Math.min(index, 12) * 8}ms`}
>
  <button class={['option-main', { 'image-cover': imageFit === 'cover' }]} onclick={onselect}>
    {#if src}
      <img
        {src}
        alt={title}
        loading="lazy"
        draggable="false"
        onerror={() => {
          failed = true;
        }}
      />
    {:else}
      <span class="option-placeholder">NO IMAGE</span>
    {/if}
    {#if selected}<span class="option-check"><Check size={12} strokeWidth={3} /></span>{/if}
    {#if badge}<span class="option-badge">{badge}</span>{/if}
  </button>
  {#if showFavorite}
    <button
      class={['option-heart', { active: favorite }]}
      onclick={onfavorite}
      aria-label={favorite ? 'Remove from favorites' : 'Add to favorites'}
    >
      <Heart
        size={13}
        strokeWidth={1.5}
        absoluteStrokeWidth
        fill={favorite ? 'currentColor' : 'none'}
      />
    </button>
  {/if}
  {#if showName}
    <div class="option-meta">
      <span class="option-title ellipsis">{title}</span>
      {#if subtitle}<span class="option-subtitle ellipsis">{subtitle}</span>{/if}
    </div>
  {/if}
</div>

<style>
  .option-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    animation: card-in 0.45s cubic-bezier(0.22, 1, 0.36, 1) both;
  }
  @keyframes card-in {
    from {
      transform: translateY(8px) scale(0.985);
    }
    to {
      transform: none;
    }
  }
  .option-main {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    aspect-ratio: 16 / 9;
    padding: 8px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background:
      radial-gradient(
        ellipse 120% 100% at 50% 0%,
        color-mix(in srgb, var(--rarity) 20%, transparent),
        transparent 72%
      ),
      var(--surface);
    cursor: pointer;
    overflow: hidden;
    transition:
      border-color 0.25s ease,
      box-shadow 0.3s ease;
  }
  .option-main:hover {
    border-color: var(--border-strong);
  }
  .selected .option-main {
    border-color: var(--accent);
    box-shadow:
      0 0 0 1px var(--accent),
      0 0 18px var(--accent-soft);
  }
  .option-main img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    filter: drop-shadow(0 4px 8px rgba(0, 0, 0, 0.45));
    transition: transform 0.35s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .option-main.image-cover {
    padding: 0;
  }
  .option-main.image-cover img {
    object-fit: cover;
  }
  .option-main:hover img {
    transform: scale(1.05);
  }
  .option-placeholder {
    font-size: 13px;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }
  .option-check {
    position: absolute;
    right: 6px;
    top: 6px;
    width: 19px;
    height: 19px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-contrast);
    font-size: 11px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .option-badge {
    position: absolute;
    left: 6px;
    bottom: 6px;
    font-size: 9.5px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-weight: 700;
    background: var(--surface-3);
    border: 1px solid var(--border-strong);
    color: var(--text-2);
    padding: 1px 6px;
    border-radius: 999px;
  }
  .option-heart {
    position: absolute;
    left: 6px;
    top: 6px;
    border: 0;
    padding: 0;
    background: rgba(10, 13, 19, 0.72);
    color: var(--text-2);
    width: 25px;
    height: 25px;
    border-radius: 7px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    line-height: 0;
    opacity: 0;
    transition:
      opacity 0.25s ease,
      color 0.25s ease;
  }
  .option-heart :global(svg) {
    display: block;
    flex: none;
  }
  .option-card:hover .option-heart,
  .option-heart.active {
    opacity: 1;
  }
  .option-heart.active {
    color: var(--accent);
  }
  .option-heart:hover {
    color: var(--accent-strong);
    background: rgba(10, 13, 19, 0.95);
  }
  .option-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: 0 2px;
  }
  .option-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .option-subtitle {
    font-size: 11px;
    color: var(--text-3);
  }
</style>
