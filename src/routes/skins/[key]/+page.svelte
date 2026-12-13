<script lang="ts">
  import { page } from "$app/state";
  import SkinBrowserView from "#lib/components/SkinBrowserView.svelte";
  import { buildNavSkinItems } from "#lib/data/constants";
  import type { NavSkinItem } from "#lib/types";

  const items = buildNavSkinItems();
  const key = $derived(page.params.key ?? "");
  const item = $derived<NavSkinItem>(items.find((i) => i.key === key) ?? fallback(key));

  function fallback(k: string): NavSkinItem {
    const [slotCode = "", variant = ""] = k.split("::");
    const label = variant ? variant.replace(/\b\w/g, (c) => c.toUpperCase()) : k;
    return { key: k, label, slotCode, variant, group: "Rifles" };
  }
</script>

{#key item.key}
  <SkinBrowserView {item} />
{/key}
