<script lang="ts">
  import { onMount } from 'svelte';

  interface Props {
    hint: string;
    onUnlock: (password: string) => Promise<boolean>;
  }

  let { hint, onUnlock }: Props = $props();

  let password = $state('');
  let showPassword = $state(false);
  let showHint = $state(false);
  let verifying = $state(false);
  let errorMsg = $state('');
  let shake = $state(false);
  let inputEl = $state<HTMLInputElement | null>(null);

  onMount(() => {
    inputEl?.focus();
  });

  function triggerShake() {
    shake = false;
    requestAnimationFrame(() => {
      shake = true;
    });
  }

  async function handleSubmit(e: Event) {
    e.preventDefault();
    if (verifying) return;
    if (!password) {
      errorMsg = '请输入应用密码';
      triggerShake();
      inputEl?.focus();
      return;
    }

    verifying = true;
    errorMsg = '';
    try {
      const ok = await onUnlock(password);
      if (!ok) {
        errorMsg = '密码不正确，请重试';
        password = '';
        triggerShake();
        inputEl?.focus();
      }
    } catch (err) {
      errorMsg = String(err);
      triggerShake();
    } finally {
      verifying = false;
    }
  }
</script>

<main class="lock-shell">
  <form class="lock-card" class:shake onsubmit={handleSubmit}>
    <div class="lock-badge" aria-hidden="true">🔒</div>
    <h1 class="lock-title">Trace 已锁定</h1>
    <p class="lock-subtitle">输入本地应用密码后查看与记录日记</p>

    <div class="pw-row">
      <input
        bind:this={inputEl}
        class="pw-input"
        type={showPassword ? 'text' : 'password'}
        bind:value={password}
        placeholder="输入应用密码"
        autocomplete="current-password"
        disabled={verifying}
      />
      <button
        type="button"
        class="toggle-btn"
        onclick={() => (showPassword = !showPassword)}
        aria-label={showPassword ? '隐藏密码' : '显示密码'}
      >
        {showPassword ? '隐藏' : '显示'}
      </button>
    </div>

    {#if errorMsg}
      <p class="err-msg" role="alert">{errorMsg}</p>
    {/if}

    <button type="submit" class="unlock-btn" disabled={verifying}>
      {verifying ? '验证中…' : '解锁进入'}
    </button>

    {#if hint.trim()}
      <div class="hint-area">
        <button type="button" class="hint-toggle" onclick={() => (showHint = !showHint)}>
          {showHint ? '收起密码提示' : '查看密码提示'}
        </button>
        {#if showHint}
          <p class="hint-text">提示：{hint}</p>
        {/if}
      </div>
    {/if}
  </form>
</main>

<style>
  .lock-shell {
    height: 100%;
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
    background: var(--bg);
  }

  .lock-card {
    width: 100%;
    max-width: 360px;
    padding: 28px 24px 24px;
    border-radius: 16px;
    background: var(--surface);
    border: 1px solid var(--border);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    text-align: center;
  }

  .lock-card.shake {
    animation: lock-shake 0.32s ease;
  }

  @keyframes lock-shake {
    0%, 100% { transform: translateX(0); }
    20% { transform: translateX(-7px); }
    40% { transform: translateX(6px); }
    60% { transform: translateX(-5px); }
    80% { transform: translateX(4px); }
  }

  .lock-badge {
    width: 48px;
    height: 48px;
    border-radius: 14px;
    background: var(--accent-soft);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 22px;
  }

  .lock-title {
    margin: 2px 0 0;
    font-size: 18px;
    font-weight: 700;
  }

  .lock-subtitle {
    margin: 0 0 6px;
    font-size: 13px;
    color: var(--muted);
  }

  .pw-row {
    width: 100%;
    display: flex;
    gap: 6px;
  }

  .pw-input {
    flex: 1;
    min-width: 0;
    padding: 9px 12px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 14px;
    outline: none;
  }

  .pw-input:focus {
    border-color: var(--accent);
  }

  .toggle-btn {
    padding: 0 12px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }

  .toggle-btn:hover {
    border-color: var(--accent);
    color: var(--accent);
  }

  .err-msg {
    margin: 0;
    font-size: 12px;
    color: var(--danger);
  }

  .unlock-btn {
    width: 100%;
    padding: 10px 14px;
    border-radius: 9px;
    background: var(--accent);
    color: var(--accent-fg);
    font-size: 14px;
    font-weight: 600;
    margin-top: 2px;
  }

  .unlock-btn:hover:not(:disabled) {
    opacity: 0.92;
  }

  .hint-area {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }

  .hint-toggle {
    font-size: 12px;
    color: var(--muted);
    text-decoration: underline;
  }

  .hint-toggle:hover {
    color: var(--accent);
  }

  .hint-text {
    margin: 0;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--bg);
    border: 1px solid var(--border);
    font-size: 12px;
    color: var(--text);
    word-break: break-word;
  }
</style>
