<script lang="ts">
  import arrowRight from "#lib/assets/icons/arrow-right.svg";
  import check from "#lib/assets/icons/check.svg";
  import cog from "#lib/assets/icons/cog-6-tooth.svg";
  import search from "#lib/assets/icons/magnifying-glass.svg";
  import pencilSquare from "#lib/assets/icons/pencil-square.svg";
  import rectangleStack from "#lib/assets/icons/rectangle-stack.svg";
  import rectangleStackSolid from "#lib/assets/icons/rectangle-stack.solid.svg";
  import squares2x2 from "#lib/assets/icons/squares-2x2.svg";
  import squares2x2Solid from "#lib/assets/icons/squares-2x2.solid.svg";
  import star from "#lib/assets/icons/star.svg";
  import starSolid from "#lib/assets/icons/star.solid.svg";
  import trash from "#lib/assets/icons/trash.svg";
  import xMark from "#lib/assets/icons/x-mark.svg";

  const icons = {
    arrowRight,
    check,
    cog,
    search,
    pencilSquare,
    rectangleStack,
    rectangleStackSolid,
    squares2x2,
    squares2x2Solid,
    star,
    starSolid,
    trash,
    xMark,
  };

  interface Props {
    name: keyof typeof icons;
    size?: number;
  }
  let { name, size = 16 }: Props = $props();
</script>

<span
  class="icon"
  style:--icon-url={`url("${icons[name]}")`}
  style:width={`${size}px`}
  style:height={`${size}px`}
  aria-hidden="true"
></span>

<style>
  .icon {
    display: inline-block;
    flex: none;
    background-color: currentColor;
    -webkit-mask: var(--icon-url) center / contain no-repeat;
    mask: var(--icon-url) center / contain no-repeat;
  }
</style>
