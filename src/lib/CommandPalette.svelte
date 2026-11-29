<script lang="ts">
  import Icons from './Icons.svelte';
  import type { CommandItem } from './types';

  interface Props {
    open: boolean;
    commands: CommandItem[];
    onClose: () => void;
  }

  let { open = false, commands = [], onClose }: Props = $props();

  let searchQuery = $state('');
  let selectedIndex = $state(0);
  let searchInputRef = $state<HTMLInputElement | null>(null);

  let filteredCommands = $derived(
    commands.filter((cmd) => {
      if (!searchQuery.trim()) return true;
      const q = searchQuery.toLowerCase().trim();
      return (
        cmd.title.toLowerCase().includes(q) ||
        (cmd.subtitle && cmd.subtitle.toLowerCase().includes(q)) ||
        cmd.category.toLowerCase().includes(q)
      );
    })
  );

  $effect(() => {
    if (open) {
      searchQuery = '';
      selectedIndex = 0;
      setTimeout(() => {
        searchInputRef?.focus();
      }, 30);
    }
  });

  $effect(() => {
    // Reset index when search query changes
    if (searchQuery !== undefined) {
      selectedIndex = 0;
    }
  });

  function handleKeyDown(e: KeyboardEvent) {
    if (!open) return;

    if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (filteredCommands.length > 0) {
        selectedIndex = (selectedIndex + 1) % filteredCommands.length;
      }
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (filteredCommands.length > 0) {
        selectedIndex = (selectedIndex - 1 + filteredCommands.length) % filteredCommands.length;
      }
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const selected = filteredCommands[selectedIndex];
      if (selected) {
        onClose();
        selected.action();
      }
    } else if (e.key === 'Escape') {
      e.preventDefault();
      onClose();
    }
  }

  function handleBackdropClick(e: MouseEvent) {
    if (e.target === e.currentTarget) {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if open}
  <div
    class="aura-palette-backdrop"
    onclick={handleBackdropClick}
    role="dialog"
    aria-modal="true"
    aria-label="Universal Command Palette"
    tabindex="-1"
    onkeydown={(e) => e.key === 'Escape' && onClose()}
  >
    <div class="aura-palette-box">
      <div class="palette-search-row">
        <Icons name="search" size={16} class="search-icon" />
        <input
          bind:this={searchInputRef}
          bind:value={searchQuery}
          type="text"
          class="palette-input"
          placeholder="Type a command or search actions..."
          spellcheck="false"
          autocomplete="off"
        />
        <button type="button" class="esc-btn" onclick={onClose} aria-label="Close command palette">
          <kbd class="esc-kbd">Esc</kbd>
        </button>
      </div>

      <div class="palette-results" role="listbox">
        {#if filteredCommands.length === 0}
          <div class="no-results">
            No commands matching "{searchQuery}"
          </div>
        {:else}
          {#each filteredCommands as cmd, idx}
            <button
              type="button"
              class="palette-item"
              class:is-active={idx === selectedIndex}
              onclick={() => {
                onClose();
                cmd.action();
              }}
              onmouseenter={() => (selectedIndex = idx)}
              role="option"
              aria-selected={idx === selectedIndex}
            >
              <div class="item-main">
                <span class="category-tag">{cmd.category}</span>
                <span class="item-title">{cmd.title}</span>
                {#if cmd.subtitle}
                  <span class="item-subtitle">{cmd.subtitle}</span>
                {/if}
              </div>

              {#if cmd.shortcut}
                <div class="item-shortcut">
                  {#each cmd.shortcut.split('+') as keyPart}
                    <kbd>{keyPart.trim()}</kbd>
                  {/each}
                </div>
              {/if}
            </button>
          {/each}
        {/if}
      </div>

      <div class="palette-footer">
        <span><kbd>↑</kbd> <kbd>↓</kbd> navigate</span>
        <span><kbd>↵</kbd> select</span>
        <span><kbd>esc</kbd> close</span>
      </div>
    </div>
  </div>
{/if}

<style>
  .aura-palette-backdrop {
    position: fixed;
    inset: 0;
    z-index: 2000;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(4px);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 12vh;
    animation: fadeIn 0.1s ease;
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  .aura-palette-box {
    width: 600px;
    max-width: 90vw;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border);
    border-radius: 8px;
    box-shadow: 0 20px 40px -10px rgba(0, 0, 0, 0.5), 0 10px 15px -3px rgba(0, 0, 0, 0.4);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .palette-search-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.85rem 1rem;
    border-bottom: 1px solid var(--aura-border);
    background: var(--aura-surface);
  }

  :global(.search-icon) {
    color: var(--aura-text-muted);
  }

  .palette-input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    font-size: 0.95rem;
    color: var(--aura-text);
    font-family: inherit;
  }

  .palette-input::placeholder {
    color: var(--aura-text-faint);
  }

  .esc-btn {
    background: transparent;
    border: none;
    padding: 0;
    cursor: pointer;
  }

  .esc-kbd {
    background: var(--aura-surface-hover);
    border: 1px solid var(--aura-border);
    color: var(--aura-text-muted);
    font-size: 0.7rem;
    padding: 0.15rem 0.45rem;
    border-radius: 4px;
    font-family: var(--aura-font-mono);
  }

  .palette-results {
    max-height: 380px;
    overflow-y: auto;
    padding: 0.4rem;
  }

  .no-results {
    padding: 2rem;
    text-align: center;
    font-size: 0.85rem;
    color: var(--aura-text-muted);
  }

  .palette-item {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.55rem 0.75rem;
    background: transparent;
    border: none;
    border-radius: 5px;
    color: var(--aura-text);
    cursor: pointer;
    text-align: left;
    font-family: inherit;
    transition: background 0.08s ease;
  }

  .palette-item.is-active {
    background: var(--aura-surface-active);
  }

  .item-main {
    display: flex;
    align-items: center;
    gap: 0.65rem;
    overflow: hidden;
  }

  .category-tag {
    font-size: 0.68rem;
    font-weight: 600;
    padding: 0.12rem 0.4rem;
    border-radius: 3px;
    background: var(--aura-surface-hover);
    color: var(--aura-text-muted);
    letter-spacing: 0.03em;
  }

  .item-title {
    font-size: 0.86rem;
    font-weight: 500;
    color: var(--aura-text);
  }

  .item-subtitle {
    font-size: 0.75rem;
    color: var(--aura-text-faint);
    margin-left: 0.35rem;
  }

  .item-shortcut {
    display: flex;
    gap: 0.25rem;
  }

  .item-shortcut kbd,
  .palette-footer kbd {
    background: var(--aura-kbd-bg);
    border: 1px solid var(--aura-border-subtle);
    color: var(--aura-text-muted);
    font-size: 0.7rem;
    padding: 0.15rem 0.4rem;
    border-radius: 3px;
    font-family: var(--aura-font-mono);
  }

  .palette-footer {
    display: flex;
    align-items: center;
    gap: 1.25rem;
    padding: 0.55rem 1rem;
    border-top: 1px solid var(--aura-border-subtle);
    background: var(--aura-surface);
    font-size: 0.72rem;
    color: var(--aura-text-faint);
  }
</style>
