const SHOW_DELAY_MS = 120;
const GAP = 10;
const VIEWPORT_PAD = 8;

type TooltipText = string | null | undefined;

export function tooltip(node: HTMLElement, initialText?: TooltipText) {
  let text = initialText ?? "";
  let tip: HTMLDivElement | null = null;
  let showTimer: ReturnType<typeof setTimeout> | null = null;

  function clearTimer() {
    if (showTimer !== null) {
      clearTimeout(showTimer);
      showTimer = null;
    }
  }

  function hide() {
    clearTimer();
    tip?.remove();
    tip = null;
  }

  function place() {
    if (!tip) return;
    const anchor = node.getBoundingClientRect();
    const box = tip.getBoundingClientRect();
    let left = anchor.right + GAP;
    let flipped = false;
    if (left + box.width > window.innerWidth - VIEWPORT_PAD) {
      left = anchor.left - GAP - box.width;
      flipped = true;
    }
    const top = Math.min(
      Math.max(VIEWPORT_PAD, anchor.top + anchor.height / 2 - box.height / 2),
      window.innerHeight - box.height - VIEWPORT_PAD,
    );
    tip.style.left = `${Math.round(left)}px`;
    tip.style.top = `${Math.round(top)}px`;
    tip.classList.toggle("flip", flipped);
  }

  function show() {
    showTimer = null;
    if (!text || tip || !node.isConnected) return;
    tip = document.createElement("div");
    tip.className = "app-tooltip";
    tip.setAttribute("role", "tooltip");
    tip.textContent = text;
    document.body.appendChild(tip);
    place();
  }

  function schedule() {
    if (!text || tip || showTimer !== null) return;
    showTimer = setTimeout(show, SHOW_DELAY_MS);
  }

  node.addEventListener("pointerenter", schedule);
  node.addEventListener("pointerleave", hide);
  node.addEventListener("pointerdown", hide);
  node.addEventListener("focus", schedule);
  node.addEventListener("blur", hide);
  window.addEventListener("scroll", hide, true);
  window.addEventListener("resize", hide);

  return {
    update(nextText?: TooltipText) {
      text = nextText ?? "";
      if (!text) hide();
    },
    destroy() {
      hide();
      node.removeEventListener("pointerenter", schedule);
      node.removeEventListener("pointerleave", hide);
      node.removeEventListener("pointerdown", hide);
      node.removeEventListener("focus", schedule);
      node.removeEventListener("blur", hide);
      window.removeEventListener("scroll", hide, true);
      window.removeEventListener("resize", hide);
    },
  };
}
