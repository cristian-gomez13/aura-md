<script lang="ts">
  import Icons from './Icons.svelte';
  import type { FileEntry } from './ipc';

  interface Props {
    collapsed: boolean;
    currentFilePath: string;
    folderPath: string;
    fileList: FileEntry[];
    recentFiles: string[];
    onSelectFile: (path: string) => void;
    onNewFile: () => void;
    onOpenFile: () => void;
    onOpenFolder: () => void;
    onToggleCollapse: () => void;
    onOpenSettings?: () => void;
  }

  let {
    collapsed = false,
    currentFilePath = '',
    folderPath = '',
    fileList = [],
    recentFiles = [],
    onSelectFile,
    onNewFile,
    onOpenFile,
    onOpenFolder,
    onToggleCollapse,
    onOpenSettings,
  }: Props = $props();

  let filterQuery = $state('');

  let filteredFiles = $derived(
    fileList.filter((item) => {
      if (!filterQuery.trim()) return true;
      return item.name.toLowerCase().includes(filterQuery.toLowerCase().trim());
    })
  );

  function getBaseName(pathStr: string): string {
    const parts = pathStr.split(/[/\\]/);
    return parts[parts.length - 1] || pathStr;
  }
</script>

<aside class="aura-sidebar" class:is-collapsed={collapsed}>
  {#if !collapsed}
    <div class="sidebar-top">
      <div class="sidebar-header">
        <span class="sidebar-title">WORKSPACE</span>
        <div class="header-actions">
          <button
            type="button"
            class="icon-btn"
            title="New File (Ctrl+N)"
            onclick={onNewFile}
          >
            <Icons name="plus" size={14} />
          </button>
          <button
            type="button"
            class="icon-btn"
            title="Open File (Ctrl+O)"
            onclick={onOpenFile}
          >
            <Icons name="file" size={14} />
          </button>
          <button
            type="button"
            class="icon-btn"
            title="Open Folder..."
            onclick={onOpenFolder}
          >
            <Icons name="folder-open" size={14} />
          </button>
          <button
            type="button"
            class="icon-btn"
            title="Collapse Sidebar (Ctrl+B)"
            onclick={onToggleCollapse}
          >
            <Icons name="sidebar" size={14} />
          </button>
        </div>
      </div>

      {#if folderPath}
        <div class="folder-crumb" title={folderPath}>
          <Icons name="folder" size={12} />
          <span>{getBaseName(folderPath)}</span>
        </div>
      {/if}

      <div class="filter-box">
        <Icons name="search" size={12} class="filter-icon" />
        <input
          type="text"
          bind:value={filterQuery}
          placeholder="Filter files..."
          class="filter-input"
        />
        {#if filterQuery}
          <button
            type="button"
            class="clear-filter"
            onclick={() => (filterQuery = '')}
          >
            ×
          </button>
        {/if}
      </div>
    </div>

    <div class="sidebar-content">
      {#if fileList.length > 0}
        <div class="section-label">DIRECTORY FILES</div>
        <ul class="file-list">
          {#each filteredFiles as file}
            <li>
              <button
                type="button"
                class="file-row"
                class:is-active={currentFilePath === file.path}
                onclick={() => onSelectFile(file.path)}
                title={file.path}
              >
                <Icons name={file.is_dir ? 'folder' : 'file'} size={14} />
                <span class="file-name">{file.name}</span>
              </button>
            </li>
          {/each}
          {#if filteredFiles.length === 0}
            <li class="empty-note">No matching files</li>
          {/if}
        </ul>
      {:else if recentFiles.length > 0}
        <div class="section-label">RECENT DOCUMENTS</div>
        <ul class="file-list">
          {#each recentFiles as recentPath}
            <li>
              <button
                type="button"
                class="file-row"
                class:is-active={currentFilePath === recentPath}
                onclick={() => onSelectFile(recentPath)}
                title={recentPath}
              >
                <Icons name="file" size={14} />
                <span class="file-name">{getBaseName(recentPath)}</span>
              </button>
            </li>
          {/each}
        </ul>
      {:else}
        <div class="sidebar-empty">
          <p>No workspace folder open.</p>
          <button type="button" class="btn-text" onclick={onOpenFolder}>
            Open Folder...
          </button>
        </div>
      {/if}
    </div>

    <div class="sidebar-footer">
      <div class="sidebar-footer-row">
        <button
          type="button"
          class="sidebar-settings-btn"
          onclick={onOpenSettings}
          title="Open Settings (Ctrl+,)"
        >
          <Icons name="settings" size={13} />
          <span>Settings</span>
        </button>
        <span class="shortcut-tip"><kbd>Ctrl+P</kbd> palette</span>
      </div>
    </div>
  {:else}
    <div class="collapsed-strip">
      <button
        type="button"
        class="icon-btn uncollapse"
        title="Expand Sidebar (Ctrl+B)"
        onclick={onToggleCollapse}
      >
        <Icons name="sidebar" size={16} />
      </button>
      <button
        type="button"
        class="icon-btn"
        title="New File (Ctrl+N)"
        onclick={onNewFile}
      >
        <Icons name="plus" size={14} />
      </button>
      <button
        type="button"
        class="icon-btn"
        title="Open File (Ctrl+O)"
        onclick={onOpenFile}
      >
        <Icons name="file" size={14} />
      </button>
      <button
        type="button"
        class="icon-btn"
        title="Open Folder..."
        onclick={onOpenFolder}
      >
        <Icons name="folder-open" size={14} />
      </button>
      <button
        type="button"
        class="icon-btn"
        title="Settings (Ctrl+,)"
        onclick={onOpenSettings}
      >
        <Icons name="settings" size={14} />
      </button>
    </div>
  {/if}
</aside>

<style>
  .aura-sidebar {
    width: 260px;
    background: var(--aura-surface);
    border-right: 1px solid var(--aura-border);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    user-select: none;
    transition: width 0.15s cubic-bezier(0.16, 1, 0.3, 1);
    flex-shrink: 0;
  }

  .aura-sidebar.is-collapsed {
    width: 48px;
  }

  .sidebar-top {
    padding: 0.75rem 0.85rem;
    border-bottom: 1px solid var(--aura-border-subtle);
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .sidebar-title {
    font-size: 0.68rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    color: var(--aura-text-faint);
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 0.2rem;
  }

  .icon-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    padding: 0.3rem;
    border-radius: 4px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.1s ease;
  }

  .icon-btn:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
  }

  .folder-crumb {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.75rem;
    font-weight: 500;
    color: var(--aura-text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0.15rem 0;
  }

  .filter-box {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border-subtle);
    padding: 0.25rem 0.5rem;
    border-radius: 4px;
  }

  :global(.filter-icon) {
    color: var(--aura-text-faint);
  }

  .filter-input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    font-size: 0.76rem;
    color: var(--aura-text);
    font-family: inherit;
  }

  .filter-input::placeholder {
    color: var(--aura-text-faint);
  }

  .clear-filter {
    background: transparent;
    border: none;
    color: var(--aura-text-faint);
    cursor: pointer;
    font-size: 0.9rem;
    line-height: 1;
  }

  .sidebar-content {
    flex: 1;
    overflow-y: auto;
    padding: 0.6rem 0.4rem;
  }

  .section-label {
    font-size: 0.65rem;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--aura-text-faint);
    padding: 0.2rem 0.5rem 0.4rem 0.5rem;
  }

  .file-list {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .file-row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 0.5rem;
    border-radius: 4px;
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    font-family: inherit;
    font-size: 0.8rem;
    text-align: left;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .file-row:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
  }

  .file-row.is-active {
    background: var(--aura-surface-active);
    color: var(--aura-text);
    font-weight: 500;
  }

  .file-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty-note {
    font-size: 0.75rem;
    color: var(--aura-text-faint);
    padding: 0.5rem;
    font-style: italic;
  }

  .sidebar-empty {
    padding: 1.5rem 0.75rem;
    text-align: center;
    font-size: 0.78rem;
    color: var(--aura-text-faint);
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    align-items: center;
  }

  .btn-text {
    background: transparent;
    border: none;
    color: var(--aura-accent);
    font-size: 0.78rem;
    cursor: pointer;
    font-weight: 500;
    padding: 0;
  }

  .btn-text:hover {
    text-decoration: underline;
  }

  .sidebar-footer {
    padding: 0.5rem 0.75rem;
    border-top: 1px solid var(--aura-border-subtle);
  }

  .sidebar-footer-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .sidebar-settings-btn {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    font-size: 0.75rem;
    font-family: inherit;
    padding: 0.2rem 0.4rem;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .sidebar-settings-btn:hover {
    color: var(--aura-text);
    background: var(--aura-surface-hover);
  }

  .shortcut-tip {
    font-size: 0.68rem;
    color: var(--aura-text-faint);
  }

  .shortcut-tip kbd {
    background: var(--aura-kbd-bg);
    border: 1px solid var(--aura-border-subtle);
    padding: 0.1rem 0.3rem;
    border-radius: 3px;
    font-family: var(--aura-font-mono);
  }

  .collapsed-strip {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 0.75rem 0;
    gap: 0.6rem;
  }

  .collapsed-strip .uncollapse {
    color: var(--aura-text);
    margin-bottom: 0.5rem;
  }
</style>
