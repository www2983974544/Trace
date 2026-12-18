<script lang="ts">
  import {
    clearAppPassword,
    setAppPassword,
    testGeminiConnection,
  } from '../lib/api';
  import type { AppSettings, LockStatus } from '../lib/types';

  interface Props {
    settings: AppSettings;
    lockStatus: LockStatus;
    showBackButton?: boolean;
    onBackToWrite?: () => void;
    onSaveSettings: (next: AppSettings) => Promise<void>;
    onLockStatusChange: (next: LockStatus) => void;
    onLockNow: () => void;
  }

  let {
    settings,
    lockStatus,
    showBackButton = false,
    onBackToWrite,
    onSaveSettings,
    onLockStatusChange,
    onLockNow,
  }: Props = $props();

  const MODEL_PRESETS = [
    'gemini-3.5-flash-lite',
    'gemini-3.5-flash',
    'gemini-3.6-flash',
    'gemini-3.7-flash',
    'gemini-3.8-flash',
    'gemini-4-hydrogen',
    'gemini-4-argon',
    'gemini-4-carbon',
    'gemini-4-neon',
  ] as const;

  // 密码管理状态
  let pwMode = $state<'idle' | 'change' | 'disable'>('idle');
  let curPassword = $state('');
  let newPassword = $state('');
  let confirmPassword = $state('');
  let pwHint = $state('');
  let pwBusy = $state(false);
  let pwOkMsg = $state('');
  let pwErrMsg = $state('');

  // 隐私模糊与主题即时保存状态
  let privacySaving = $state(false);
  let privacyStatusMsg = $state('');

  // Gemini 设置状态
  let apiKey = $state('');
  let model = $state('gemini-3.8-flash');
  let baseUrl = $state('');
  let showKey = $state(false);
  let savingGemini = $state(false);
  let geminiStatusMsg = $state('');
  let geminiErrMsg = $state('');
  let testing = $state(false);
  let testOkMsg = $state('');
  let testErrMsg = $state('');

  let lastSettingsKey = '';
  $effect(() => {
    const sig = `${settings.geminiApiKey}\u0000${settings.geminiModel}\u0000${settings.geminiBaseUrl}`;
    if (sig !== lastSettingsKey) {
      lastSettingsKey = sig;
      apiKey = settings.geminiApiKey;
      model = settings.geminiModel || 'gemini-3.8-flash';
      baseUrl = settings.geminiBaseUrl;
    }
  });

  function resetPasswordForm() {
    curPassword = '';
    newPassword = '';
    confirmPassword = '';
    pwHint = lockStatus.enabled ? lockStatus.hint : '';
  }

  function openPwSubMode(mode: 'change' | 'disable') {
    pwMode = pwMode === mode ? 'idle' : mode;
    pwOkMsg = '';
    pwErrMsg = '';
    resetPasswordForm();
  }

  async function handleEnableOrChangePassword(e: Event) {
    e.preventDefault();
    if (pwBusy) return;
    pwOkMsg = '';
    pwErrMsg = '';

    if (lockStatus.enabled && !curPassword) {
      pwErrMsg = '请输入当前密码以确认身份';
      return;
    }
    if (Array.from(newPassword).length < 4) {
      pwErrMsg = '新密码长度至少需要 4 位';
      return;
    }
    if (newPassword !== confirmPassword) {
      pwErrMsg = '两次输入的新密码不一致';
      return;
    }

    pwBusy = true;
    const wasEnabled = lockStatus.enabled;
    try {
      const updated = await setAppPassword(
        wasEnabled ? curPassword : null,
        newPassword,
        pwHint,
      );
      onLockStatusChange(updated);
      pwMode = 'idle';
      resetPasswordForm();
      pwOkMsg = wasEnabled ? '应用密码已更新' : '应用密码锁已开启';
    } catch (err) {
      pwErrMsg = String(err);
    } finally {
      pwBusy = false;
    }
  }

  async function handleDisablePassword(e: Event) {
    e.preventDefault();
    if (pwBusy) return;
    pwOkMsg = '';
    pwErrMsg = '';

    if (!curPassword) {
      pwErrMsg = '请输入当前密码以关闭密码锁';
      return;
    }

    pwBusy = true;
    try {
      const updated = await clearAppPassword(curPassword);
      onLockStatusChange(updated);
      pwMode = 'idle';
      curPassword = '';
      pwHint = '';
      pwOkMsg = '应用密码锁已关闭';
    } catch (err) {
      pwErrMsg = String(err);
    } finally {
      pwBusy = false;
    }
  }

  async function handleTogglePrivacyBlur() {
    if (privacySaving) return;
    privacySaving = true;
    privacyStatusMsg = '';
    const nextVal = !settings.privacyBlurEnabled;
    try {
      await onSaveSettings({
        ...settings,
        privacyBlurEnabled: nextVal,
      });
      privacyStatusMsg = nextVal
        ? '已开启写作防窥模糊（可在写作顶栏临时切换）'
        : '已关闭写作防窥模糊';
    } catch (err) {
      privacyStatusMsg = String(err);
    } finally {
      privacySaving = false;
    }
  }

  async function handleSelectTheme(nextTheme: string) {
    if (settings.theme === nextTheme) return;
    try {
      await onSaveSettings({
        ...settings,
        theme: nextTheme,
      });
    } catch (err) {
      geminiErrMsg = String(err);
    }
  }

  async function handleSaveGemini() {
    if (savingGemini) return;
    savingGemini = true;
    geminiStatusMsg = '';
    geminiErrMsg = '';
    try {
      await onSaveSettings({
        ...settings,
        geminiApiKey: apiKey,
        geminiModel: model,
        geminiBaseUrl: baseUrl,
      });
      geminiStatusMsg = 'Gemini 接口设置已保存';
    } catch (err) {
      geminiErrMsg = String(err);
    } finally {
      savingGemini = false;
    }
  }

  async function handleTestConnection() {
    if (testing) return;
    testing = true;
    testOkMsg = '';
    testErrMsg = '';
    try {
      const res = await testGeminiConnection(apiKey, model, baseUrl);
      const preview = res.replyPreview ? ` · 回复：${res.replyPreview}` : '';
      testOkMsg = `模型 ${res.model} 可用（耗时 ${res.latencyMs} 毫秒${preview}）`;
    } catch (err) {
      testErrMsg = String(err);
    } finally {
      testing = false;
    }
  }
</script>

<section class="settings-shell">
  <header class="settings-topbar">
    <div class="topbar-left">
      {#if showBackButton && onBackToWrite}
        <button type="button" class="back-btn" onclick={onBackToWrite}>← 返回写作</button>
      {/if}
      <h1 class="page-title">设置</h1>
    </div>
  </header>

  <div class="settings-scroll">
    <div class="settings-container">
      <!-- 隐私与安全 -->
      <section class="card" aria-label="隐私与安全">
        <div class="card-head">
          <h2 class="card-title">隐私与安全</h2>
          <span class="status-pill" class:on={lockStatus.enabled}>
            {lockStatus.enabled ? '密码锁已开启' : '未设密码'}
          </span>
        </div>

        <div class="sub-block">
          <div class="row-between">
            <div>
              <div class="item-title">应用密码锁</div>
              <p class="item-desc">
                每次启动软件需输入密码解锁；密码仅保存在本机，不参与备份或 Wi-Fi 快传，忘记密码无法找回。
              </p>
            </div>
            {#if lockStatus.enabled}
              <button type="button" class="secondary-btn" onclick={onLockNow}>
                立即锁定
              </button>
            {/if}
          </div>

          {#if !lockStatus.enabled}
            <form class="pw-form" onsubmit={handleEnableOrChangePassword}>
              <div class="pw-grid">
                <label class="field">
                  <span class="field-label">设置密码（至少 4 位）</span>
                  <input
                    class="text-input"
                    type="password"
                    bind:value={newPassword}
                    placeholder="输入新密码"
                    autocomplete="new-password"
                  />
                </label>
                <label class="field">
                  <span class="field-label">确认密码</span>
                  <input
                    class="text-input"
                    type="password"
                    bind:value={confirmPassword}
                    placeholder="再次输入新密码"
                    autocomplete="new-password"
                  />
                </label>
              </div>
              <label class="field">
                <span class="field-label">密码提示（选填，忘记密码时辅助回忆）</span>
                <input
                  class="text-input"
                  type="text"
                  maxlength="80"
                  bind:value={pwHint}
                  placeholder="例如：常用数字组合"
                />
              </label>
              <div>
                <button type="submit" class="primary-btn" disabled={pwBusy}>
                  {pwBusy ? '保存中…' : '开启应用密码'}
                </button>
              </div>
            </form>
          {:else}
            <div class="pw-actions-row">
              <button
                type="button"
                class="secondary-btn"
                class:active-outline={pwMode === 'change'}
                onclick={() => openPwSubMode('change')}
              >
                {pwMode === 'change' ? '收起修改' : '修改密码'}
              </button>
              <button
                type="button"
                class="danger-btn"
                class:active-outline={pwMode === 'disable'}
                onclick={() => openPwSubMode('disable')}
              >
                {pwMode === 'disable' ? '收起关闭' : '关闭密码锁'}
              </button>
            </div>

            {#if pwMode === 'change'}
              <form class="pw-form" onsubmit={handleEnableOrChangePassword}>
                <label class="field">
                  <span class="field-label">当前密码</span>
                  <input
                    class="text-input"
                    type="password"
                    bind:value={curPassword}
                    placeholder="输入当前密码"
                    autocomplete="current-password"
                  />
                </label>
                <div class="pw-grid">
                  <label class="field">
                    <span class="field-label">新密码（至少 4 位）</span>
                    <input
                      class="text-input"
                      type="password"
                      bind:value={newPassword}
                      placeholder="输入新密码"
                      autocomplete="new-password"
                    />
                  </label>
                  <label class="field">
                    <span class="field-label">确认新密码</span>
                    <input
                      class="text-input"
                      type="password"
                      bind:value={confirmPassword}
                      placeholder="再次输入新密码"
                      autocomplete="new-password"
                    />
                  </label>
                </div>
                <label class="field">
                  <span class="field-label">密码提示（选填）</span>
                  <input
                    class="text-input"
                    type="text"
                    maxlength="80"
                    bind:value={pwHint}
                    placeholder="留空则清除提示"
                  />
                </label>
                <div>
                  <button type="submit" class="primary-btn" disabled={pwBusy}>
                    {pwBusy ? '保存中…' : '确认修改密码'}
                  </button>
                </div>
              </form>
            {:else if pwMode === 'disable'}
              <form class="pw-form" onsubmit={handleDisablePassword}>
                <label class="field">
                  <span class="field-label">输入当前密码以关闭密码锁</span>
                  <input
                    class="text-input"
                    type="password"
                    bind:value={curPassword}
                    placeholder="输入当前密码"
                    autocomplete="current-password"
                  />
                </label>
                <div>
                  <button type="submit" class="danger-solid-btn" disabled={pwBusy}>
                    {pwBusy ? '处理中…' : '确认关闭密码锁'}
                  </button>
                </div>
              </form>
            {/if}
          {/if}

          {#if pwOkMsg}
            <p class="msg-ok">{pwOkMsg}</p>
          {/if}
          {#if pwErrMsg}
            <p class="msg-err">{pwErrMsg}</p>
          {/if}
        </div>

        <div class="sub-block">
          <div class="row-between">
            <div class="toggle-info">
              <div class="item-title">写作防窥模糊（文字打完自动隐藏）</div>
              <p class="item-desc">
                打字上屏约 0.8 秒后每个字自动模糊隐藏，鼠标悬停或手指按住局部聚光灯清晰；同时覆盖预览与移动端卡片，编辑器顶栏可随时临时暂显。
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={settings.privacyBlurEnabled}
              aria-label="写作防窥模糊开关"
              class="switch-btn"
              class:on={settings.privacyBlurEnabled}
              disabled={privacySaving}
              onclick={handleTogglePrivacyBlur}
            >
              <span class="switch-thumb"></span>
            </button>
          </div>
          {#if privacyStatusMsg}
            <p class="msg-ok">{privacyStatusMsg}</p>
          {/if}
        </div>
      </section>

      <!-- 界面外观 -->
      <section class="card" aria-label="界面外观">
        <div class="card-head">
          <h2 class="card-title">界面外观</h2>
        </div>
        <div class="preset-row">
          {#each [['system', '跟随系统'], ['light', '浅色'], ['dark', '深色']] as [val, lbl]}
            <button
              type="button"
              class="preset-btn"
              class:active={settings.theme === val}
              onclick={() => void handleSelectTheme(val)}
            >
              {lbl}
            </button>
          {/each}
        </div>
      </section>

      <!-- Gemini 大模型接口 -->
      <section class="card" aria-label="Gemini 大模型接口">
        <div class="card-head">
          <h2 class="card-title">Gemini 大模型接口</h2>
        </div>

        <label class="field">
          <span class="field-label">API Key（仅存本地私有数据库，不参与同步）</span>
          <div class="key-row">
            <input
              class="text-input"
              type={showKey ? 'text' : 'password'}
              bind:value={apiKey}
              placeholder="AIza..."
            />
            <button type="button" class="mini-btn" onclick={() => (showKey = !showKey)}>
              {showKey ? '隐藏' : '显示'}
            </button>
          </div>
        </label>

        <div class="field">
          <span class="field-label">模型名称（Gemini 3.5+，可点选或手动输入）</span>
          <div class="preset-row">
            {#each MODEL_PRESETS as preset}
              <button
                type="button"
                class="preset-btn"
                class:active={model === preset}
                onclick={() => (model = preset)}
              >{preset}</button>
            {/each}
          </div>
          <input class="text-input" type="text" bind:value={model} placeholder="gemini-3.8-flash" />
        </div>

        <label class="field">
          <span class="field-label">自定义代理 Base URL（可选，留空走官方地址）</span>
          <input
            class="text-input"
            type="url"
            bind:value={baseUrl}
            placeholder="https://generativelanguage.googleapis.com"
          />
        </label>

        <div class="gemini-actions">
          <button type="button" class="primary-btn" disabled={savingGemini} onclick={handleSaveGemini}>
            {savingGemini ? '保存中…' : '保存 Gemini 设置'}
          </button>
          <button
            type="button"
            class="secondary-btn"
            disabled={testing || savingGemini}
            onclick={handleTestConnection}
          >
            {testing ? '测试中…' : '测试连接'}
          </button>
        </div>

        {#if geminiStatusMsg}
          <p class="msg-ok">{geminiStatusMsg}</p>
        {/if}
        {#if geminiErrMsg}
          <p class="msg-err">{geminiErrMsg}</p>
        {/if}
        {#if testOkMsg}
          <p class="msg-ok">{testOkMsg}</p>
        {/if}
        {#if testErrMsg}
          <p class="msg-err">{testErrMsg}</p>
        {/if}
      </section>
    </div>
  </div>
</section>

<style>
  .settings-shell {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg);
  }

  .settings-topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 20px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .topbar-left {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .page-title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .back-btn {
    padding: 4px 10px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 12px;
  }

  .settings-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 18px 20px 28px;
  }

  .settings-container {
    max-width: 680px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    box-shadow: var(--shadow);
  }

  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .card-title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .status-pill {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--muted);
    font-weight: 600;
  }

  .status-pill.on {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--accent);
  }

  .sub-block {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .sub-block + .sub-block {
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }

  .row-between {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
  }

  .toggle-info {
    min-width: 0;
    flex: 1;
  }

  .item-title {
    font-size: 13px;
    font-weight: 600;
  }

  .item-desc {
    margin: 3px 0 0;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.5;
  }

  .pw-form {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border-radius: 9px;
    background: var(--bg);
    border: 1px solid var(--border);
  }

  .pw-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .pw-actions-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .switch-btn {
    width: 44px;
    height: 24px;
    padding: 2px;
    border-radius: 999px;
    background: var(--border);
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
    transition: background 0.18s ease;
  }

  .switch-btn.on {
    background: var(--accent);
  }

  .switch-thumb {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
    transform: translateX(0);
    transition: transform 0.18s ease;
  }

  .switch-btn.on .switch-thumb {
    transform: translateX(20px);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .field-label {
    font-size: 12px;
    color: var(--muted);
  }

  .key-row {
    display: flex;
    gap: 6px;
  }

  .text-input {
    width: 100%;
    padding: 7px 10px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--surface);
    font-size: 13px;
    outline: none;
  }

  .pw-form .text-input {
    background: var(--surface);
  }

  .text-input:focus {
    border-color: var(--accent);
  }

  .mini-btn,
  .preset-btn,
  .secondary-btn,
  .danger-btn {
    padding: 6px 11px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 12px;
    white-space: nowrap;
  }

  .secondary-btn:hover:not(:disabled),
  .mini-btn:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  .danger-btn {
    color: var(--danger);
  }

  .danger-btn:hover:not(:disabled) {
    border-color: var(--danger);
  }

  .active-outline {
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
  }

  .preset-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .preset-btn.active {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
  }

  .gemini-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .primary-btn,
  .danger-solid-btn,
  .gemini-actions .secondary-btn {
    min-height: 36px;
    padding: 8px 14px;
    border-radius: 8px;
    font-size: 13px;
  }

  .primary-btn {
    background: var(--accent);
    color: var(--accent-fg);
    font-weight: 600;
  }

  .danger-solid-btn {
    background: var(--danger);
    color: #ffffff;
    font-weight: 600;
  }

  .msg-ok {
    margin: 0;
    font-size: 12px;
    color: var(--success);
  }

  .msg-err {
    margin: 0;
    font-size: 12px;
    color: var(--danger);
  }

  @media (max-width: 768px) {
    .settings-topbar {
      padding: calc(10px + env(safe-area-inset-top)) 14px 10px;
    }

    .settings-scroll {
      padding: 14px 14px 24px;
    }

    .pw-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
