<script lang="ts">
  import Icons from './Icons.svelte';
  import type { DocumentStats, EditorViewMode, ThemeId } from './types';
  import { THEMES } from './themes';

  interface Props {
    stats: DocumentStats;
    currentFilePath: string;
    isDirty: boolean;
    activeThemeId: ThemeId;
    viewMode: EditorViewMode;
    statusNotification: string;
    onToggleViewMode: () => void;
    onCycleTheme: () => void;
    onOpenCommandPalette: () => void;
    onOpenExportModal: () => void;
    onOpenSettings?: () => void;
  }

  let {
    stats,
    currentFilePath,
    isDirty = false,
    activeThemeId,
    viewMode,
    statusNotification = '',
    onToggleViewMode,
    onCycleTheme,
    onOpenExportModal,
    onOpenSettings,
  }: Props = $props();

  let activeTheme = $derived(THEMES[activeThemeId] || THEMES.obsidian);

  function getBaseName(pathStr: string): string {
    if (!pathStr) return 'Untitled Document';
    const parts = pathStr.split(/[/\\]/);
    return parts[parts.length - 1] || pathStr;
  }
</script>

<footer class="aura-status-bar">
  <div class="status-left">
    <div class="file-status" title={currentFilePath || 'Unsaved Document'}>
      <span class="file-indicator" class:is-dirty={isDirty}></span>
      <span class="file-name">{getBaseName(currentFilePath)}</span>
      {#if isDirty}
        <span class="dirty-label">Modified</span>
      {/if}
    </div>

    {#if statusNotification}
      <span class="divider">/</span>
      <span class="status-note">{statusNotification}</span>
    {/if}
  </div>

  <div class="status-right">
    <div class="stats-group">
      <span>{stats.words.toLocaleString()} words</span>
      <span class="bullet">·</span>
      <span>{stats.characters.toLocaleString()} chars</span>
      <span class="bullet">·</span>
      <span>{stats.readingTimeMinutes} min read</span>
    </div>

    <span class="divider">/</span>

    <button
      type="button"
      class="status-btn"
      onclick={onToggleViewMode}
      title="Switch Editor View (Live / Split / Raw)"
    >
      <Icons name="eye" size={12} />
      <span class="mode-text">
        {viewMode === 'live' ? 'Live View' : viewMode === 'split' ? 'Split View' : 'Raw Source'}
      </span>
    </button>

    <button
      type="button"
      class="status-btn theme-badge"
      onclick={onCycleTheme}
      title="Click to cycle theme (or use Ctrl+P)"
    >
      <Icons name="palette" size={12} />
      <span>{activeTheme.name}</span>
    </button>

    <button
      type="button"
      class="status-btn"
      onclick={onOpenSettings}
      title="Open Preferences & Settings (Ctrl+,)"
    >
      <Icons name="settings" size={12} />
      <span>Settings</span>
    </button>

    <button
      type="button"
      class="status-btn export-quick-btn"
      onclick={onOpenExportModal}
      title="Export Document"
    >
      <Icons name="export" size={12} />
      <span>Export</span>
    </button>
  </div>
</footer>

<style>
  .aura-status-bar {
    height: 28px;
    background: var(--aura-surface);
    border-top: 1px solid var(--aura-border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 0.85rem;
    font-size: 0.72rem;
    color: var(--aura-text-muted);
    user-select: none;
    flex-shrink: 0;
    z-index: 50;
  }

  .status-left,
  .status-right {
    display: flex;
    align-items: center;
    gap: 0.65rem;
  }

  .file-status {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }

  .file-indicator {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--aura-text-faint);
  }

  .file-indicator.is-dirty {
    background: var(--aura-accent);
  }

  .file-name {
    font-weight: 500;
    color: var(--aura-text);
  }

  .dirty-label {
    font-size: 0.65rem;
    color: var(--aura-text-faint);
  }

  .divider {
    color: var(--aura-border);
  }

  .status-note {
    color: var(--aura-text-muted);
    font-style: italic;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 300px;
  }

  .stats-group {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    color: var(--aura-text-faint);
  }

  .bullet {
    color: var(--aura-border);
  }

  .status-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    font-family: inherit;
    font-size: 0.72rem;
    display: flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.2rem 0.45rem;
    border-radius: 3px;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .status-btn:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
  }

  .theme-badge {
    color: var(--aura-text);
    font-weight: 500;
  }

  .export-quick-btn {
    background: var(--aura-surface-hover);
    color: var(--aura-accent);
    font-weight: 500;
  }

  .mode-text {
    font-weight: 600;
    font-size: 0.68rem;
    letter-spacing: 0.02em;
  }
</style>
