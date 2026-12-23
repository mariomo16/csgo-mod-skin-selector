<script lang="ts">
  import { Check, Heart } from "@lucide/svelte";
  import { rarityColor } from "#lib/data/rarities";

  interface Props {
    title: string;
    subtitle?: string;
    image?: string | null;
    imageFit?: "contain" | "cover";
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
    imageFit = "contain",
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
  class={["option-card", { selected }]}
  style:--rarity={rarityColor(rarity)}
  style:animation-delay={`${Math.min(index, 12) * 12}ms`}
>
  <div class="option-media">
    <button class={["option-main", { "image-cover": imageFit === "cover" }]} onclick={onselect}>
      {#if src}
        <img
          src={src}
          alt={title}
          loading="lazy"
          draggable="false"
          onerror={() => {
            failed = true;
          }}
        />
      {:else}
        <span class="option-placeholder">No image</span>
      {/if}
    </button>
    {#if showFavorite}
      <button
        class={["option-heart", { active: favorite }]}
        onclick={onfavorite}
        aria-label={favorite ? "Remove from favorites" : "Add to favorites"}
        aria-pressed={favorite}
      >
        <Heart size={16} strokeWidth={2} fill={favorite ? "currentColor" : "none"} />
      </button>
    {/if}
    {#if selected}
      <span class="option-check" aria-hidden="true"><Check size={15} strokeWidth={3} /></span>
    {/if}
    {#if badge}<span class="option-badge">{badge}</span>{/if}
  </div>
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
    min-width: 0;
    border-radius: 20px;
    background: var(--surface-container-low);
    box-shadow: 0 0 0 1px var(--border-subtle);
    overflow: hidden;
    contain: layout style paint;
    animation: card-in 0.4s var(--ease-out) both;
    transition:
      background 0.2s var(--ease),
      box-shadow 0.2s var(--ease),
      transform 0.2s var(--ease);
  }
  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .option-card:hover {
    background: var(--surface-container);
    box-shadow:
      0 0 0 1px var(--border-subtle),
      0 14px 30px -20px rgba(0, 0, 0, 0.75);
    transform: translateY(-2px);
  }
  .option-card.selected {
    background: var(--surface-container);
    box-shadow:
      0 0 0 2px var(--accent),
      0 16px 34px -22px color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .option-card.selected:hover {
    transform: translateY(-1px);
  }
  .option-media {
    position: relative;
  }
  .option-main {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    aspect-ratio: 16 / 9;
    padding: 14px 14px 16px;
    border: 0;
    font-family: inherit;
    cursor: pointer;
    overflow: hidden;
    background:
      radial-gradient(
        115% 95% at 50% 112%,
        color-mix(in srgb, var(--rarity) 40%, transparent),
        transparent 68%
      ),
      linear-gradient(160deg, var(--surface-2), var(--surface-container-low) 75%);
  }
  .option-main:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .option-main img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    filter: drop-shadow(0 8px 14px rgba(0, 0, 0, 0.45));
    transition: transform 0.35s var(--ease-out);
  }
  .option-main.image-cover {
    padding: 0;
  }
  .option-main.image-cover img {
    object-fit: cover;
    filter: none;
  }
  .option-card:hover .option-main img {
    transform: scale(1.06) rotate(-0.4deg);
  }
  .option-placeholder {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-3);
  }
  .option-check {
    position: absolute;
    right: 10px;
    top: 10px;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-contrast);
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 4px 12px -2px rgba(0, 0, 0, 0.5);
    pointer-events: none;
  }
  .option-badge {
    position: absolute;
    left: 10px;
    bottom: 10px;
    padding: 3px 8px;
    border-radius: var(--radius-full);
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--text-2);
    background: color-mix(in srgb, var(--bg) 72%, transparent);
  }
  .option-heart {
    position: absolute;
    left: 10px;
    top: 10px;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    color: var(--text);
    background: color-mix(in srgb, var(--bg) 60%, transparent);
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease),
      transform 0.15s var(--ease);
  }
  .option-heart:hover {
    background: var(--surface-4);
    color: #ff9aa0;
    transform: scale(1.06);
  }
  .option-heart:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .option-heart.active {
    color: #ff8f96;
    background: color-mix(in srgb, var(--danger) 26%, var(--bg));
  }
  .option-heart :global(svg) {
    display: block;
    flex: none;
  }
  .option-meta {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    padding: 10px 15px 13px;
  }
  .option-title {
    font-size: 13px;
    font-weight: 600;
    letter-spacing: -0.005em;
    color: var(--text);
  }
  .option-subtitle {
    font-size: 11.5px;
    color: var(--text-3);
  }
</style>
