<script lang="ts">
  import Icons from './Icons.svelte';
  import type { ThemeId, UserSettings, EditorViewMode } from './types';
  import { THEMES, THEME_LIST } from './themes';
  import { check } from '@tauri-apps/plugin-updater';

  interface Props {
    open: boolean;
    activeThemeId: ThemeId;
    settings: UserSettings;
    onClose: () => void;
    onSelectTheme: (id: ThemeId) => void;
    onUpdateSettings: (newSettings: UserSettings) => void;
    onOpenExtensions?: () => void;
  }

  let {
    open = false,
    activeThemeId,
    settings,
    onClose,
    onSelectTheme,
    onUpdateSettings,
    onOpenExtensions,
  }: Props = $props();

  type TabId = 'appearance' | 'typography' | 'editor' | 'shortcuts' | 'about';
  let activeTab = $state<TabId>('appearance');

  function handleKeyDown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      onClose();
    }
  }

  function update<K extends keyof UserSettings>(key: K, value: UserSettings[K]) {
    onUpdateSettings({
      ...settings,
      [key]: value,
    });
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if open}
  <div
    class="aura-modal-backdrop"
    onclick={(e) => {
      if (e.target === e.currentTarget) onClose();
    }}
    role="dialog"
    aria-modal="true"
    aria-label="Aura MD Settings"
    tabindex="-1"
    onkeydown={(e) => e.key === 'Escape' && onClose()}
  >
    <div class="aura-settings-box">
      <!-- Header -->
      <div class="settings-header">
        <div class="header-title">
          <Icons name="settings" size={16} />
          <h3>Preferences & Settings</h3>
        </div>
        <button type="button" class="close-btn" onclick={onClose} aria-label="Close Settings">
          <Icons name="x" size={14} />
        </button>
      </div>

      <!-- Layout: Navigation Sidebar + Tab Content -->
      <div class="settings-body">
        <nav class="settings-nav" aria-label="Settings categories">
          <button
            type="button"
            class="nav-item"
            class:is-active={activeTab === 'appearance'}
            onclick={() => (activeTab = 'appearance')}
          >
            <Icons name="palette" size={14} />
            <span>Appearance</span>
          </button>

          <button
            type="button"
            class="nav-item"
            class:is-active={activeTab === 'typography'}
            onclick={() => (activeTab = 'typography')}
          >
            <Icons name="heading" size={14} />
            <span>Typography</span>
          </button>

          <button
            type="button"
            class="nav-item"
            class:is-active={activeTab === 'editor'}
            onclick={() => (activeTab = 'editor')}
          >
            <Icons name="eye" size={14} />
            <span>Editor Behavior</span>
          </button>

          <button
            type="button"
            class="nav-item"
            class:is-active={activeTab === 'shortcuts'}
            onclick={() => (activeTab = 'shortcuts')}
          >
            <Icons name="search" size={14} />
            <span>Shortcuts</span>
          </button>

          <button
            type="button"
            class="nav-item"
            class:is-active={activeTab === 'about'}
            onclick={() => (activeTab = 'about')}
          >
            <Icons name="file" size={14} />
            <span>About</span>
          </button>

          {#if onOpenExtensions}
            <button
              type="button"
              class="nav-item ext-highlight"
              onclick={() => {
                onClose();
                onOpenExtensions();
              }}
            >
              <Icons name="puzzle" size={14} />
              <span>Extensions & Themes...</span>
            </button>
          {/if}
        </nav>

        <section class="settings-content">
          <!-- 1. APPEARANCE -->
          {#if activeTab === 'appearance'}
            <div class="tab-pane">
              <h4>Curated Theme Engine</h4>
              <p class="tab-desc">
                Select an aesthetic palette. All active theme variables automatically carry over to exported PDFs, HTML, DOCX, EPUB, and Slides.
              </p>

              <div class="theme-grid">
                {#each THEME_LIST as th}
                  <button
                    type="button"
                    class="theme-card"
                    class:is-active={activeThemeId === th.id}
                    onclick={() => onSelectTheme(th.id)}
                  >
                    <div class="theme-swatch-row">
                      <span class="swatch bg" style="background: {th.cssVars['--aura-bg']};"></span>
                      <span class="swatch surface" style="background: {th.cssVars['--aura-surface']};"></span>
                      <span class="swatch accent" style="background: {th.cssVars['--aura-accent']};"></span>
                      <span class="swatch text" style="background: {th.cssVars['--aura-text']};"></span>
                    </div>

                    <div class="theme-info">
                      <span class="theme-name">{th.name}</span>
                      <span class="theme-mode-tag">{th.mode}</span>
                    </div>
                    <p class="theme-desc">{th.description}</p>
                  </button>
                {/each}
              </div>
            </div>

          <!-- 2. TYPOGRAPHY -->
          {:else if activeTab === 'typography'}
            <div class="tab-pane">
              <h4>Typography & Line Ergonomics</h4>
              <p class="tab-desc">
                Fine-tune body font scale, line spacing, and column measure for fatigue-free writing.
              </p>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Font Family</span>
                  <span class="subtitle">Body and heading typeface family</span>
                </div>
                <div class="pill-group">
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.fontFamily === 'sans'}
                    onclick={() => update('fontFamily', 'sans')}
                  >
                    Sans System
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.fontFamily === 'serif'}
                    onclick={() => update('fontFamily', 'serif')}
                  >
                    Editorial Serif
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.fontFamily === 'mono'}
                    onclick={() => update('fontFamily', 'mono')}
                  >
                    Monospace
                  </button>
                </div>
              </div>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Font Size</span>
                  <span class="subtitle">Base editor typography scale</span>
                </div>
                <div class="pill-group">
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.fontSize === '14px'}
                    onclick={() => update('fontSize', '14px')}
                  >
                    14px
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.fontSize === '16px'}
                    onclick={() => update('fontSize', '16px')}
                  >
                    16px (Standard)
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.fontSize === '18px'}
                    onclick={() => update('fontSize', '18px')}
                  >
                    18px (Large)
                  </button>
                </div>
              </div>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Line Height</span>
                  <span class="subtitle">Vertical breathing room between sentences</span>
                </div>
                <div class="pill-group">
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.lineHeight === '1.5'}
                    onclick={() => update('lineHeight', '1.5')}
                  >
                    1.5 Compact
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.lineHeight === '1.7'}
                    onclick={() => update('lineHeight', '1.7')}
                  >
                    1.7 Comfortable
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.lineHeight === '1.9'}
                    onclick={() => update('lineHeight', '1.9')}
                  >
                    1.9 Relaxed
                  </button>
                </div>
              </div>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Column Measure</span>
                  <span class="subtitle">Golden-ratio buffer width for optical comfort</span>
                </div>
                <div class="pill-group">
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.maxWidth === '65ch'}
                    onclick={() => update('maxWidth', '65ch')}
                  >
                    65ch Focus
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.maxWidth === '72ch'}
                    onclick={() => update('maxWidth', '72ch')}
                  >
                    72ch Standard
                  </button>
                  <button
                    type="button"
                    class="pill-btn"
                    class:is-active={settings.maxWidth === '100%'}
                    onclick={() => update('maxWidth', '100%')}
                  >
                    Full Width
                  </button>
                </div>
              </div>
            </div>

          <!-- 3. EDITOR BEHAVIOR -->
          {:else if activeTab === 'editor'}
            <div class="tab-pane">
              <h4>Editor Behavior & Reading</h4>
              <p class="tab-desc">
                Preferences for layout synchronization and metrics.
              </p>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Reading Speed (WPM)</span>
                  <span class="subtitle">Used to estimate reading time in status bar</span>
                </div>
                <input
                  type="number"
                  min="100"
                  max="500"
                  step="25"
                  value={settings.readingSpeedWpm}
                  oninput={(e) => update('readingSpeedWpm', Number((e.target as HTMLInputElement).value) || 200)}
                  class="number-input"
                />
              </div>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Default Export Format</span>
                  <span class="subtitle">Pre-selected format when opening export modal</span>
                </div>
                <select
                  value={settings.defaultExportFormat}
                  onchange={(e) => update('defaultExportFormat', (e.target as HTMLSelectElement).value as any)}
                  class="select-input"
                >
                  <option value="pdf">Styled PDF Document</option>
                  <option value="html">Standalone HTML5</option>
                  <option value="docx">Microsoft Word (.docx)</option>
                  <option value="epub">eBook Package (.epub)</option>
                  <option value="slides">Presentation Slides</option>
                </select>
              </div>

              <div class="form-row">
                <div class="row-label">
                  <span class="title">Split-Selection Synchronizer</span>
                  <span class="subtitle">Clicking/selecting any block in live view instantly highlights and selects raw text</span>
                </div>
                <span class="badge-active">Enabled</span>
              </div>
            </div>

          <!-- 4. SHORTCUTS -->
          {:else if activeTab === 'shortcuts'}
            <div class="tab-pane">
              <h4>Keyboard Shortcuts Catalog</h4>
              <p class="tab-desc">
                Designed for high-speed, mouse-free productivity.
              </p>

              <div class="shortcuts-table">
                <div class="sc-row">
                  <span class="sc-desc">Universal Command Palette</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>P</kbd> or <kbd>F1</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Open Preferences / Settings</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>,</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Inline Block Menu</span>
                  <div class="sc-keys"><kbd>/</kbd> (on any line)</div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Toggle Distraction-Free Zen Mode</span>
                  <div class="sc-keys"><kbd>F11</kbd> or <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Z</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Toggle Sidebar</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>B</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Cycle View (Live / Split / Raw)</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>/</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Save Document (Atomic)</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>S</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Export Document Dialog</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>E</kbd></div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Format Bold</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>B</kbd> (in editor)</div>
                </div>
                <div class="sc-row">
                  <span class="sc-desc">Format Italic</span>
                  <div class="sc-keys"><kbd>Ctrl</kbd> + <kbd>I</kbd></div>
                </div>
              </div>
            </div>

          <!-- 5. ABOUT -->
          {:else if activeTab === 'about'}
            <div class="tab-pane about-pane">
              <div class="about-hero">
                <img class="logo-mark" src="/logo.svg" alt="" width="32" height="32" />
                <div class="hero-text">
                  <h3>Aura MD</h3>
                  <span class="version">Version 0.1.8 • Desktop Edition</span>
                </div>
              </div>

              <p class="about-desc">
                A modern, distraction-free Markdown desktop environment engineered with a native Rust / Tauri v2 backend and Svelte 5 frontend. Strictly compliant with anti-slop design principles: authentic typography, zero fake metrics, and universal multi-format exports.
              </p>

              <div class="spec-grid">
                <div class="spec-item">
                  <span class="spec-label">Desktop Engine</span>
                  <span class="spec-val">Tauri v2 + Rust Core</span>
                </div>
                <div class="spec-item">
                  <span class="spec-label">Frontend Stack</span>
                  <span class="spec-val">Svelte 5 + TypeScript</span>
                </div>
                <div class="spec-item">
                  <span class="spec-label">Storage Integrity</span>
                  <span class="spec-val">Atomic sync & replace</span>
                </div>
                <div class="spec-item">
                  <span class="spec-label">Universal Exporter</span>
                  <span class="spec-val">PDF, HTML, DOCX, EPUB, Slides</span>
                </div>
              </div>

              <div class="changelog">
                <h4>Version History</h4>
                <ul>
                  <li><strong>0.1.8</strong> - Version description updated.</li>
                  <li><strong>0.1.7</strong> - Updates fixed.</li>
                  <li><strong>0.1.6</strong> - Enlarged window buttons.</li>
                  <li><strong>0.1.4</strong> - Window icons; updater endpoint fix.</li>
                  <li><strong>0.1.3</strong> - Smoother window controls; visible update errors.</li>
                  <li><strong>0.1.2</strong> — Fixed About version label; window controls permission.</li>
                  <li><strong>0.1.1</strong> — Auto-updater scaffolding; maximized startup.</li>
                  <li><strong>0.1.0</strong> — Initial release.</li>
                </ul>
              </div>

              <div class="update-check">
                <button type="button" class="btn primary" onclick={async () => {
                  try {
                    const u = await check();
                    alert(u ? `Update ${u.version} available` : 'No update available');
                    if (u) { await u.downloadAndInstall(); const { relaunch } = await import('@tauri-apps/plugin-process'); await relaunch(); }
                  } catch (e) { alert(`Update check failed: ${e}`); }
                }}>Check for updates</button>
              </div>
            </div>
          {/if}
        </section>
      </div>

      <!-- Footer -->
      <div class="settings-footer">
        <button type="button" class="btn primary" onclick={onClose}>
          Done
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .aura-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 2150;
    background: rgba(0, 0, 0, 0.65);
    backdrop-filter: blur(4px);
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 1rem;
    animation: fadeIn 0.12s ease;
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  .aura-settings-box {
    width: 720px;
    height: 520px;
    max-width: 95vw;
    max-height: 90vh;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border);
    border-radius: 8px;
    box-shadow: 0 20px 40px -10px rgba(0, 0, 0, 0.5);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .settings-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.85rem 1.25rem;
    border-bottom: 1px solid var(--aura-border);
    background: var(--aura-surface);
  }

  .header-title {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    color: var(--aura-text);
  }

  .header-title h3 {
    margin: 0;
    font-size: 0.95rem;
    font-weight: 600;
  }

  .close-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    cursor: pointer;
    padding: 0.25rem;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .close-btn:hover {
    color: var(--aura-text);
    background: var(--aura-surface-hover);
  }

  .settings-body {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .settings-nav {
    width: 180px;
    border-right: 1px solid var(--aura-border-subtle);
    background: var(--aura-surface);
    padding: 0.75rem 0.5rem;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    flex-shrink: 0;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    width: 100%;
    padding: 0.5rem 0.65rem;
    border-radius: 5px;
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    font-family: inherit;
    font-size: 0.82rem;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .nav-item:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
  }

  .nav-item.is-active {
    background: var(--aura-surface-active);
    color: var(--aura-text);
    font-weight: 600;
  }

  .settings-content {
    flex: 1;
    overflow-y: auto;
    padding: 1.25rem 1.5rem;
  }

  .tab-pane h4 {
    margin: 0 0 0.35rem 0;
    font-size: 0.95rem;
    font-weight: 600;
    color: var(--aura-text);
  }

  .tab-desc {
    margin: 0 0 1.25rem 0;
    font-size: 0.8rem;
    color: var(--aura-text-muted);
    line-height: 1.4;
  }

  /* Theme Grid */
  .theme-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 0.75rem;
  }

  .theme-card {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 0.75rem;
    border-radius: 6px;
    border: 1px solid var(--aura-border-subtle);
    background: var(--aura-surface-hover);
    color: var(--aura-text);
    cursor: pointer;
    text-align: left;
    font-family: inherit;
    transition: all 0.1s ease;
  }

  .theme-card:hover {
    border-color: var(--aura-border);
  }

  .theme-card.is-active {
    border-color: var(--aura-accent);
    background: var(--aura-surface-active);
  }

  .theme-swatch-row {
    display: flex;
    gap: 0.25rem;
  }

  .swatch {
    width: 18px;
    height: 18px;
    border-radius: 3px;
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .theme-info {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .theme-name {
    font-size: 0.84rem;
    font-weight: 600;
  }

  .theme-mode-tag {
    font-size: 0.65rem;
    color: var(--aura-text-faint);
    text-transform: uppercase;
  }

  .theme-desc {
    margin: 0;
    font-size: 0.72rem;
    color: var(--aura-text-muted);
    line-height: 1.3;
  }

  /* Form Rows */
  .form-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.85rem 0;
    border-bottom: 1px solid var(--aura-border-subtle);
    gap: 1rem;
  }

  .row-label {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .row-label .title {
    font-size: 0.85rem;
    font-weight: 500;
    color: var(--aura-text);
  }

  .row-label .subtitle {
    font-size: 0.74rem;
    color: var(--aura-text-muted);
  }

  .pill-group {
    display: flex;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border-subtle);
    padding: 2px;
    border-radius: 5px;
  }

  .pill-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    font-size: 0.75rem;
    font-weight: 500;
    padding: 0.25rem 0.6rem;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .pill-btn:hover {
    color: var(--aura-text);
  }

  .pill-btn.is-active {
    background: var(--aura-surface-active);
    color: var(--aura-text);
    font-weight: 600;
  }

  .number-input {
    width: 80px;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.35rem 0.5rem;
    border-radius: 4px;
    font-size: 0.82rem;
    font-family: inherit;
    outline: none;
  }

  .select-input {
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.35rem 0.65rem;
    border-radius: 4px;
    font-size: 0.82rem;
    font-family: inherit;
    outline: none;
  }

  .badge-active {
    background: var(--aura-surface-hover);
    color: var(--aura-accent);
    font-size: 0.72rem;
    font-weight: 600;
    padding: 0.2rem 0.5rem;
    border-radius: 3px;
    border: 1px solid var(--aura-border);
  }

  /* Shortcuts Table */
  .shortcuts-table {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .sc-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.45rem 0.65rem;
    background: var(--aura-surface-hover);
    border-radius: 4px;
  }

  .sc-desc {
    font-size: 0.82rem;
    color: var(--aura-text);
  }

  .sc-keys {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.75rem;
    color: var(--aura-text-faint);
  }

  .sc-keys kbd {
    background: var(--aura-kbd-bg);
    border: 1px solid var(--aura-border-subtle);
    padding: 0.15rem 0.4rem;
    border-radius: 3px;
    font-family: var(--aura-font-mono);
    font-size: 0.72rem;
    color: var(--aura-text-muted);
  }

  /* About */
  .about-hero {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 1rem;
  }

  .about-hero .logo-mark {
    width: 32px;
    height: 32px;
    display: block;
  }

  .about-hero h3 {
    margin: 0;
    font-size: 1.15rem;
    color: var(--aura-text);
  }

  .about-hero .version {
    font-size: 0.75rem;
    color: var(--aura-text-muted);
  }

  .about-desc {
    font-size: 0.84rem;
    color: var(--aura-text-muted);
    line-height: 1.5;
    margin-bottom: 1.25rem;
  }

  .spec-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.75rem;
  }

  .spec-item {
    display: flex;
    flex-direction: column;
    padding: 0.65rem;
    background: var(--aura-surface-hover);
    border-radius: 5px;
    border: 1px solid var(--aura-border-subtle);
  }

  .spec-label {
    font-size: 0.7rem;
    color: var(--aura-text-faint);
    text-transform: uppercase;
    font-weight: 600;
  }

  .spec-val {
    font-size: 0.85rem;
    color: var(--aura-text);
    font-weight: 500;
    margin-top: 0.15rem;
  }

  .settings-footer {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    padding: 0.75rem 1.25rem;
    border-top: 1px solid var(--aura-border);
    background: var(--aura-surface);
  }

  .btn {
    background: var(--aura-surface-hover);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.45rem 1rem;
    border-radius: 5px;
    font-size: 0.82rem;
    font-weight: 500;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.1s ease;
  }

  .btn.primary {
    background: var(--aura-accent);
    color: var(--aura-accent-fg);
    border-color: var(--aura-accent);
    font-weight: 600;
  }

  .btn.primary:hover {
    opacity: 0.92;
  }
</style>
