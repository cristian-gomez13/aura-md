<script lang="ts">
  import Icons from './Icons.svelte';
  import type { EditorTab } from './types';

  interface Props {
    tabs: EditorTab[];
    activeTabId: string;
    onSelectTab: (id: string) => void;
    onCloseTab: (id: string) => void;
    onNewTab: () => void;
  }

  let {
    tabs = [],
    activeTabId = '',
    onSelectTab,
    onCloseTab,
    onNewTab,
  }: Props = $props();

  function getBaseName(pathStr: string | null, fallbackTitle: string): string {
    if (!pathStr) return fallbackTitle || 'Untitled';
    const parts = pathStr.split(/[/\\]/);
    return parts[parts.length - 1] || fallbackTitle || 'Untitled';
  }
</script>

<div class="aura-tabbar" role="tablist" aria-label="Open Document Tabs">
  <div class="tab-strip">
    {#each tabs as tab, idx}
      <div
        class="tab-item"
        class:is-active={tab.id === activeTabId}
        onclick={() => onSelectTab(tab.id)}
        role="tab"
        aria-selected={tab.id === activeTabId}
        tabindex="0"
        onkeydown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            onSelectTab(tab.id);
          }
        }}
        title={tab.path || tab.title}
      >
        <span class="tab-index" aria-hidden="true">{idx + 1}</span>
        <span class="tab-title">{getBaseName(tab.path, tab.title)}</span>

        {#if tab.isDirty}
          <span class="dirty-dot" title="Modified"></span>
        {/if}

        <button
          type="button"
          class="tab-close-btn"
          onclick={(e) => {
            e.stopPropagation();
            onCloseTab(tab.id);
          }}
          title="Close tab (Ctrl+W)"
          aria-label="Close {tab.title}"
        >
          <Icons name="x" size={12} />
        </button>
      </div>
    {/each}
  </div>

  <button
    type="button"
    class="new-tab-btn"
    onclick={onNewTab}
    title="New tab (Ctrl+T / Ctrl+N)"
    aria-label="Open New Tab"
  >
    <Icons name="plus" size={14} />
  </button>
</div>

<style>
  .aura-tabbar {
    display: flex;
    align-items: center;
    height: 36px;
    background: var(--aura-surface);
    border-bottom: 1px solid var(--aura-border);
    user-select: none;
    flex-shrink: 0;
    overflow: hidden;
  }

  .tab-strip {
    display: flex;
    align-items: stretch;
    height: 100%;
    overflow-x: auto;
    scrollbar-width: none; /* Hide scrollbar for tabs */
  }

  .tab-strip::-webkit-scrollbar {
    display: none;
  }

  .tab-item {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    padding: 0 0.85rem;
    height: 100%;
    background: transparent;
    border-right: 1px solid var(--aura-border-subtle);
    border-top: 2px solid transparent;
    color: var(--aura-text-muted);
    font-size: 0.78rem;
    cursor: pointer;
    max-width: 220px;
    min-width: 110px;
    transition: all 0.1s ease;
    outline: none;
  }

  .tab-item:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
  }

  .tab-item.is-active {
    background: var(--aura-bg);
    color: var(--aura-text);
    border-top-color: var(--aura-accent);
    font-weight: 500;
  }

  .tab-index {
    font-size: 0.65rem;
    font-family: var(--aura-font-mono);
    color: var(--aura-text-faint);
    opacity: 0.6;
  }

  .tab-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .dirty-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--aura-accent);
    flex-shrink: 0;
  }

  .tab-close-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-faint);
    padding: 2px;
    border-radius: 3px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0.7;
    transition: all 0.1s ease;
  }

  .tab-close-btn:hover {
    color: var(--aura-text);
    background: var(--aura-surface-hover);
    opacity: 1;
  }

  .new-tab-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    height: 100%;
    width: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.1s ease;
    flex-shrink: 0;
  }

  .new-tab-btn:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
  }
</style>
