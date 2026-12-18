<script lang="ts">
  import { onDestroy } from 'svelte';
  import { renderMarkdown } from '../lib/markdown';
  import { formatDateWithWeekday } from '../lib/prompts';
  import SpotlightBlur from './SpotlightBlur.svelte';

  interface Props {
    date: string;
    todayDate: string;
    content: string;
    saveState: 'saved' | 'saving' | 'dirty';
    privacyBlurEnabled?: boolean;
    showBackButton?: boolean;
    onInput: (value: string) => void;
    onFlush: () => void;
    onBack?: () => void;
  }

  let {
    date,
    todayDate,
    content,
    saveState,
    privacyBlurEnabled = false,
    showBackButton = false,
    onInput,
    onFlush,
    onBack,
  }: Props = $props();

  const REVEAL_HOLD_MS = 800;
  const FADE_MS = 420;
  const SPOTLIGHT_RADIUS = 56;

  type MirrorSegment =
    | { kind: 'blurred'; text: string }
    | { kind: 'char'; text: string; deadline: number; composing: boolean };

  let previewMode = $state(false);
  let blurTemporarilyPaused = $state(false);
  let textareaEl = $state<HTMLTextAreaElement | null>(null);
  let stageEl = $state<HTMLDivElement | null>(null);
  let spotActive = $state(false);

  let blurActive = $derived(privacyBlurEnabled && !blurTemporarilyPaused);
  let isToday = $derived(date === todayDate);
  let wordCount = $derived(content.replace(/\s+/g, '').length);
  let renderedHtml = $derived(previewMode ? renderMarkdown(content) : '');

  let statusText = $derived.by(() => {
    if (saveState === 'saving') return '保存中…';
    if (saveState === 'dirty') return '待保存';
    return '已保存';
  });

  // 逐字 0.8s 延时模糊跟踪状态（非响应式内部数组，由 version + nowTick 驱动渲染）
  let trackedDate = '';
  let prevChars: string[] = [];
  let freshUntil: number[] = [];
  let composing = false;
  let charVersion = $state(0);
  let nowTick = $state(Date.now());
  let blurTimer: ReturnType<typeof setTimeout> | null = null;

  function clearBlurTimer() {
    if (blurTimer) {
      clearTimeout(blurTimer);
      blurTimer = null;
    }
  }

  function scheduleNextBlurTick() {
    clearBlurTimer();
    if (!blurActive) return;

    const now = Date.now();
    let nextWake = Infinity;
    for (const deadline of freshUntil) {
      if (!Number.isFinite(deadline) || deadline === 0) continue;
      if (deadline > now && deadline < nextWake) {
        nextWake = deadline;
      }
      const settleAt = deadline + FADE_MS;
      if (settleAt > now && settleAt < nextWake) {
        nextWake = settleAt;
      }
    }

    if (Number.isFinite(nextWake)) {
      const wait = Math.max(16, Math.min(nextWake - now + 12, 2000));
      blurTimer = setTimeout(() => {
        nowTick = Date.now();
        scheduleNextBlurTick();
      }, wait);
    }
  }

  function resetAllToBlurred(text: string) {
    prevChars = Array.from(text);
    freshUntil = new Array(prevChars.length).fill(0);
    composing = false;
    nowTick = Date.now();
    charVersion += 1;
    clearBlurTimer();
  }

  function syncTextDiff(nextText: string) {
    const nextChars = Array.from(nextText);
    const oldLen = prevChars.length;
    const newLen = nextChars.length;

    let prefix = 0;
    while (prefix < oldLen && prefix < newLen && prevChars[prefix] === nextChars[prefix]) {
      prefix += 1;
    }

    let suffix = 0;
    while (
      suffix < oldLen - prefix &&
      suffix < newLen - prefix &&
      prevChars[oldLen - 1 - suffix] === nextChars[newLen - 1 - suffix]
    ) {
      suffix += 1;
    }

    const now = Date.now();
    const insertedLen = newLen - prefix - suffix;
    const insertedDeadlines = new Array(Math.max(0, insertedLen)).fill(
      composing ? Infinity : now + REVEAL_HOLD_MS,
    );

    freshUntil = [
      ...freshUntil.slice(0, prefix),
      ...insertedDeadlines,
      ...freshUntil.slice(oldLen - suffix),
    ];
    prevChars = nextChars;
    nowTick = now;
    charVersion += 1;
    scheduleNextBlurTick();
  }

  $effect(() => {
    const d = date;
    const text = content;
    const active = blurActive;

    if (d !== trackedDate) {
      trackedDate = d;
      resetAllToBlurred(text);
      return;
    }

    if (!active) {
      clearBlurTimer();
      prevChars = Array.from(text);
      freshUntil = new Array(prevChars.length).fill(0);
      spotActive = false;
      return;
    }

    if (text !== prevChars.join('')) {
      syncTextDiff(text);
    }
  });

  function handleCompositionStart() {
    composing = true;
  }

  function handleCompositionEnd() {
    composing = false;
    const now = Date.now();
    let changed = false;
    for (let i = 0; i < freshUntil.length; i += 1) {
      if (freshUntil[i] === Infinity) {
        freshUntil[i] = now + REVEAL_HOLD_MS;
        changed = true;
      }
    }
    if (changed) {
      nowTick = now;
      charVersion += 1;
      scheduleNextBlurTick();
    }
  }

  let mirrorSegments = $derived.by((): MirrorSegment[] => {
    void charVersion;
    const tick = nowTick;
    if (!blurActive) return [];

    const segs: MirrorSegment[] = [];
    let blurredRun = '';

    for (let i = 0; i < prevChars.length; i += 1) {
      const ch = prevChars[i];
      const deadline = freshUntil[i] ?? 0;
      const isComposingChar = !Number.isFinite(deadline);

      if (!isComposingChar && tick >= deadline + FADE_MS) {
        blurredRun += ch;
      } else {
        if (blurredRun) {
          segs.push({ kind: 'blurred', text: blurredRun });
          blurredRun = '';
        }
        segs.push({
          kind: 'char',
          text: ch,
          deadline,
          composing: isComposingChar,
        });
      }
    }

    if (blurredRun) {
      segs.push({ kind: 'blurred', text: blurredRun });
    }
    return segs;
  });

  function setStageSpot(clientX: number, clientY: number, offsetY = 0) {
    if (!stageEl) return;
    const rect = stageEl.getBoundingClientRect();
    stageEl.style.setProperty('--spot-x', `${clientX - rect.left}px`);
    stageEl.style.setProperty('--spot-y', `${clientY - rect.top + offsetY}px`);
  }

  function handleStagePointerEnter(e: PointerEvent) {
    if (!blurActive || e.pointerType === 'touch') return;
    setStageSpot(e.clientX, e.clientY);
    spotActive = true;
  }

  function handleStagePointerMove(e: PointerEvent) {
    if (!blurActive || e.pointerType === 'touch') return;
    setStageSpot(e.clientX, e.clientY);
    if (!spotActive) spotActive = true;
  }

  function handleStagePointerLeave(e: PointerEvent) {
    if (e.pointerType === 'touch') return;
    spotActive = false;
  }

  function handleStageTouchStart(e: TouchEvent) {
    if (!blurActive || e.touches.length === 0) return;
    const t = e.touches[0];
    setStageSpot(t.clientX, t.clientY, -32);
    spotActive = true;
  }

  function handleStageTouchMove(e: TouchEvent) {
    if (!blurActive || e.touches.length === 0) return;
    const t = e.touches[0];
    setStageSpot(t.clientX, t.clientY, -32);
    if (!spotActive) spotActive = true;
  }

  function handleStageTouchEnd() {
    spotActive = false;
  }

  onDestroy(() => {
    clearBlurTimer();
  });

  export function focusEditor() {
    if (!previewMode) {
      textareaEl?.focus();
    }
  }
</script>

<section class="editor-shell">
  <header class="editor-topbar">
    <div class="topbar-left">
      {#if showBackButton && onBack}
        <button
          type="button"
          class="back-btn"
          onclick={() => {
            onFlush();
            onBack();
          }}
        >← 返回</button>
      {/if}
      <h1 class="date-heading">{formatDateWithWeekday(date)}</h1>
      {#if isToday}
        <span class="today-tag">今日</span>
      {/if}
    </div>

    <div class="topbar-right">
      <span class="meta-text">{wordCount} 字</span>
      <span class="meta-text" class:saving={saveState !== 'saved'}>{statusText}</span>
      {#if privacyBlurEnabled}
        <button
          type="button"
          class="mode-btn"
          class:active={!blurTemporarilyPaused}
          title={blurTemporarilyPaused ? '点击恢复防窥模糊' : '点击本次会话临时清晰显示'}
          onclick={() => (blurTemporarilyPaused = !blurTemporarilyPaused)}
        >
          {blurTemporarilyPaused ? '已暂显' : '防窥中'}
        </button>
      {/if}
      <button
        type="button"
        class="mode-btn"
        class:active={previewMode}
        onclick={() => (previewMode = !previewMode)}
      >
        {previewMode ? '编辑' : '预览'}
      </button>
    </div>
  </header>

  <div class="canvas-scroll">
    <div class="canvas-inner">
      {#if previewMode}
        {#if content.trim()}
          <SpotlightBlur enabled={blurActive}>
            <article class="markdown-body">{@html renderedHtml}</article>
          </SpotlightBlur>
        {:else}
          <p class="empty-preview">这一天还没有留下文字记录，切换到「编辑」即可开始写作。</p>
        {/if}
      {:else if !blurActive}
        <textarea
          bind:this={textareaEl}
          class="diary-textarea"
          value={content}
          placeholder={isToday ? '记录今天发生了什么…（支持纯文字或轻量 Markdown）' : `补写 ${date} 的记录…`}
          oninput={(e) => onInput((e.currentTarget as HTMLTextAreaElement).value)}
          onblur={onFlush}
        ></textarea>
      {:else}
        <div
          bind:this={stageEl}
          class="editor-stage"
          class:spot-active={spotActive && content.length > 0}
          role="presentation"
          style:--spot-r={`${SPOTLIGHT_RADIUS}px`}
          onpointerenter={handleStagePointerEnter}
          onpointermove={handleStagePointerMove}
          onpointerleave={handleStagePointerLeave}
          ontouchstart={handleStageTouchStart}
          ontouchmove={handleStageTouchMove}
          ontouchend={handleStageTouchEnd}
          ontouchcancel={handleStageTouchEnd}
        >
          <div class="editor-mirror mirror-blurred" aria-hidden="true">{#if content.length === 0}<span class="mirror-placeholder">{isToday ? '记录今天发生了什么…（支持纯文字或轻量 Markdown）' : `补写 ${date} 的记录…`}</span>{:else}{#each mirrorSegments as seg}{#if seg.kind === 'blurred'}<span class="seg-blurred">{seg.text}</span>{:else}<span class="seg-char" class:is-composing={seg.composing} class:is-blurred={!seg.composing && nowTick >= seg.deadline}>{seg.text}</span>{/if}{/each}{'\u200b'}{/if}</div>

          <div class="editor-mirror mirror-clear" aria-hidden="true">{content ? `${content}\u200b` : ''}</div>

          <textarea
            bind:this={textareaEl}
            class="diary-textarea is-ghost"
            value={content}
            oncompositionstart={handleCompositionStart}
            oncompositionend={handleCompositionEnd}
            oninput={(e) => onInput((e.currentTarget as HTMLTextAreaElement).value)}
            onblur={onFlush}
          ></textarea>
        </div>
      {/if}
    </div>
  </div>
</section>

<style>
  .editor-shell {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--surface);
  }

  .editor-topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 20px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .topbar-left,
  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .date-heading {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .today-tag {
    font-size: 12px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 500;
  }

  .meta-text {
    font-size: 12px;
    color: var(--muted);
  }

  .meta-text.saving {
    color: var(--accent);
  }

  .mode-btn,
  .back-btn {
    padding: 4px 10px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 12px;
  }

  .mode-btn.active {
    background: var(--accent);
    color: var(--accent-fg);
    border-color: var(--accent);
  }

  .canvas-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px;
  }

  .canvas-inner {
    max-width: 720px;
    margin: 0 auto;
    min-height: 100%;
    display: flex;
    flex-direction: column;
  }

  .diary-textarea {
    width: 100%;
    flex: 1;
    min-height: 360px;
    padding: 0;
    margin: 0;
    resize: none;
    border: none;
    outline: none;
    background: transparent;
    font-family: inherit;
    font-size: 15px;
    line-height: 1.8;
    letter-spacing: normal;
    tab-size: 4;
    white-space: pre-wrap;
    word-break: break-word;
    overflow-wrap: break-word;
    color: var(--text);
  }

  .diary-textarea::placeholder {
    color: var(--muted);
  }

  .editor-stage {
    position: relative;
    display: grid;
    flex: 1;
    min-height: 360px;
    --spot-x: -999px;
    --spot-y: -999px;
  }

  .editor-mirror,
  .diary-textarea.is-ghost {
    grid-area: 1 / 1;
    width: 100%;
    min-height: 360px;
    padding: 0;
    margin: 0;
    font-family: inherit;
    font-size: 15px;
    line-height: 1.8;
    letter-spacing: normal;
    tab-size: 4;
    white-space: pre-wrap;
    word-break: break-word;
    overflow-wrap: break-word;
  }

  .editor-mirror {
    pointer-events: none;
    user-select: none;
    color: var(--text);
  }

  .mirror-placeholder {
    color: var(--muted);
  }

  .seg-blurred {
    filter: blur(5.5px);
    opacity: 0.72;
  }

  .seg-char {
    display: inline;
    filter: blur(0px);
    opacity: 1;
    transition: filter 0.38s ease, opacity 0.38s ease;
  }

  .seg-char.is-composing {
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 3px;
  }

  .seg-char.is-blurred {
    filter: blur(5.5px);
    opacity: 0.72;
  }

  .mirror-clear {
    opacity: 0;
  }

  .editor-stage.spot-active .mirror-blurred {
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

  .editor-stage.spot-active .mirror-clear {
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

  .diary-textarea.is-ghost {
    overflow: hidden;
    color: transparent;
    -webkit-text-fill-color: transparent;
    caret-color: var(--text);
    background: transparent;
  }

  .diary-textarea.is-ghost::selection {
    background: rgba(59, 91, 219, 0.28);
    color: transparent;
    -webkit-text-fill-color: transparent;
  }

  .empty-preview {
    color: var(--muted);
    margin: 0;
  }

  @media (max-width: 768px) {
    .editor-topbar {
      padding: calc(10px + env(safe-area-inset-top)) 14px 10px;
    }

    .canvas-scroll {
      padding: 14px 16px calc(16px + env(safe-area-inset-bottom));
    }
  }
</style>
