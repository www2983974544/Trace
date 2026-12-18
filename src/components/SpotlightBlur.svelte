<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    enabled: boolean;
    radius?: number;
    blurPx?: number;
    children: Snippet;
  }

  let { enabled, radius = 56, blurPx = 5.5, children }: Props = $props();

  let hostEl = $state<HTMLDivElement | null>(null);
  let active = $state(false);

  function setSpot(clientX: number, clientY: number, offsetY = 0) {
    if (!hostEl) return;
    const rect = hostEl.getBoundingClientRect();
    hostEl.style.setProperty('--spot-x', `${clientX - rect.left}px`);
    hostEl.style.setProperty('--spot-y', `${clientY - rect.top + offsetY}px`);
  }

  function handlePointerEnter(e: PointerEvent) {
    if (!enabled || e.pointerType === 'touch') return;
    setSpot(e.clientX, e.clientY);
    active = true;
  }

  function handlePointerMove(e: PointerEvent) {
    if (!enabled || e.pointerType === 'touch') return;
    setSpot(e.clientX, e.clientY);
    if (!active) active = true;
  }

  function handlePointerLeave(e: PointerEvent) {
    if (e.pointerType === 'touch') return;
    active = false;
  }

  function handleTouchStart(e: TouchEvent) {
    if (!enabled || e.touches.length === 0) return;
    const t = e.touches[0];
    setSpot(t.clientX, t.clientY, -30);
    active = true;
  }

  function handleTouchMove(e: TouchEvent) {
    if (!enabled || e.touches.length === 0) return;
    const t = e.touches[0];
    setSpot(t.clientX, t.clientY, -30);
    if (!active) active = true;
  }

  function handleTouchEnd() {
    active = false;
  }

  $effect(() => {
    if (!enabled) {
      active = false;
    }
  });
</script>

{#if !enabled}
  {@render children()}
{:else}
  <div
    bind:this={hostEl}
    class="spotlight-host"
    class:spot-active={active}
    role="presentation"
    style:--spot-r={`${radius}px`}
    style:--blur-px={`${blurPx}px`}
    onpointerenter={handlePointerEnter}
    onpointermove={handlePointerMove}
    onpointerleave={handlePointerLeave}
    ontouchstart={handleTouchStart}
    ontouchmove={handleTouchMove}
    ontouchend={handleTouchEnd}
    ontouchcancel={handleTouchEnd}
  >
    <div class="blur-layer">
      {@render children()}
    </div>
    <div class="clear-layer" aria-hidden="true">
      {@render children()}
    </div>
  </div>
{/if}

<style>
  .spotlight-host {
    display: grid;
    width: 100%;
    position: relative;
    --spot-x: -999px;
    --spot-y: -999px;
  }

  .blur-layer,
  .clear-layer {
    grid-area: 1 / 1;
    min-width: 0;
  }

  .blur-layer {
    filter: blur(var(--blur-px));
    transition: filter 0.16s ease;
    user-select: text;
  }

  .clear-layer {
    pointer-events: none;
    user-select: none;
    opacity: 0;
  }

  .spotlight-host.spot-active .blur-layer {
    -webkit-mask-image: radial-gradient(
      circle var(--spot-r) at var(--spot-x) var(--spot-y),
      transparent 0%,
      transparent 52%,
      #000 100%
    );
    mask-image: radial-gradient(
      circle var(--spot-r) at var(--spot-x) var(--spot-y),
      transparent 0%,
      transparent 52%,
      #000 100%
    );
  }

  .spotlight-host.spot-active .clear-layer {
    opacity: 1;
    -webkit-mask-image: radial-gradient(
      circle var(--spot-r) at var(--spot-x) var(--spot-y),
      #000 0%,
      #000 54%,
      transparent 100%
    );
    mask-image: radial-gradient(
      circle var(--spot-r) at var(--spot-x) var(--spot-y),
      #000 0%,
      #000 54%,
      transparent 100%
    );
  }
</style>
