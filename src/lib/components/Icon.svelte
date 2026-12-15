<script lang="ts">
  import arrowRight from "#lib/assets/icons/arrow-right.svg";
  import arrowsUpDown from "#lib/assets/icons/arrows-up-down.svg";
  import check from "#lib/assets/icons/check.svg";
  import chevronDown from "#lib/assets/icons/chevron-down.svg";
  import chevronUp from "#lib/assets/icons/chevron-up.svg";
  import cog from "#lib/assets/icons/cog-6-tooth.svg";
  import minus from "#lib/assets/icons/minus.svg";
  import search from "#lib/assets/icons/magnifying-glass.svg";
  import pencilSquare from "#lib/assets/icons/pencil-square.svg";
  import rectangleStack from "#lib/assets/icons/rectangle-stack.svg";
  import rectangleStackSolid from "#lib/assets/icons/rectangle-stack.solid.svg";
  import squares2x2 from "#lib/assets/icons/squares-2x2.svg";
  import squares2x2Solid from "#lib/assets/icons/squares-2x2.solid.svg";
  import square2Stack from "#lib/assets/icons/square-2-stack.svg";
  import star from "#lib/assets/icons/star.svg";
  import starSolid from "#lib/assets/icons/star.solid.svg";
  import stop from "#lib/assets/icons/stop.svg";
  import trash from "#lib/assets/icons/trash.svg";
  import xMark from "#lib/assets/icons/x-mark.svg";

  const icons = {
    arrowRight,
    arrowsUpDown,
    check,
    chevronDown,
    chevronUp,
    cog,
    minus,
    search,
    pencilSquare,
    rectangleStack,
    rectangleStackSolid,
    squares2x2,
    squares2x2Solid,
    square2Stack,
    star,
    starSolid,
    stop,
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
