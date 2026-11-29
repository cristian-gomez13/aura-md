<script lang="ts">
  import Icons from './Icons.svelte';
  import type { SlashMenuItem } from './types';

  interface Props {
    visible: boolean;
    query: string;
    x: number;
    y: number;
    onSelect: (item: SlashMenuItem) => void;
    onClose: () => void;
  }

  let { visible, query = '', x, y, onSelect, onClose }: Props = $props();

  const MENU_ITEMS: SlashMenuItem[] = [
    {
      id: 'h1',
      label: 'Heading 1',
      description: 'Major section heading',
      snippet: '# ',
    },
    {
      id: 'h2',
      label: 'Heading 2',
      description: 'Sub-section heading',
      snippet: '## ',
    },
    {
      id: 'h3',
      label: 'Heading 3',
      description: 'Topic heading',
      snippet: '### ',
    },
    {
      id: 'bullet',
      label: 'Bullet List',
      description: 'Unordered point list',
      snippet: '- ',
    },
    {
      id: 'numbered',
      label: 'Numbered List',
      description: 'Sequential ordered list',
      snippet: '1. ',
    },
    {
      id: 'task',
      label: 'Task List',
      description: 'Interactive checklist item',
      snippet: '- [ ] ',
    },
    {
      id: 'code',
      label: 'Code Block',
      description: 'Fenced code with syntax styling',
      snippet: '```typescript\n\n```',
      cursorOffset: 14,
    },
    {
      id: 'quote',
      label: 'Blockquote',
      description: 'Editorial quotation or excerpt',
      snippet: '> ',
    },
    {
      id: 'callout',
      label: 'Callout Note',
      description: 'Styled alert box for tips & notes',
      snippet: '> [!NOTE]\n> ',
    },
    {
      id: 'table',
      label: 'Table',
      description: 'Two-column structured markdown grid',
      snippet: '| Column 1 | Column 2 |\n| --- | --- |\n| Item 1 | Item 2 |',
    },
    {
      id: 'divider',
      label: 'Horizontal Rule',
      description: 'Minimalistic thematic divider',
      snippet: '---\n',
    },
  ];

  let selectedIndex = $state(0);

  let filteredItems = $derived(
    MENU_ITEMS.filter((item) => {
      if (!query) return true;
      const q = query.toLowerCase();
      return (
        item.label.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        item.id.toLowerCase().includes(q)
      );
    })
  );

  $effect(() => {
    // Reset selection index when query changes
    if (query !== undefined) {
      selectedIndex = 0;
    }
  });

  export function handleKeyDown(e: KeyboardEvent): boolean {
    if (!visible) return false;

    if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (filteredItems.length > 0) {
        selectedIndex = (selectedIndex + 1) % filteredItems.length;
      }
      return true;
    }

    if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (filteredItems.length > 0) {
        selectedIndex = (selectedIndex - 1 + filteredItems.length) % filteredItems.length;
      }
      return true;
    }

    if (e.key === 'Enter' || e.key === 'Tab') {
      e.preventDefault();
      if (filteredItems[selectedIndex]) {
        onSelect(filteredItems[selectedIndex]);
      }
      return true;
    }

    if (e.key === 'Escape') {
      e.preventDefault();
      onClose();
      return true;
    }

    return false;
  }
</script>

{#if visible && filteredItems.length > 0}
  <div
    class="aura-slash-menu"
    style="left: {Math.max(16, Math.min(x, window.innerWidth - 300))}px; top: {Math.min(y + 24, window.innerHeight - 340)}px;"
    role="listbox"
    aria-label="Block Suggestions"
  >
    <div class="menu-header">
      <span class="menu-title">BLOCKS</span>
      <span class="menu-hint">↑↓ navigate · ↵ select</span>
    </div>

    <div class="menu-list">
      {#each filteredItems as item, idx}
        <button
          type="button"
          class="menu-item"
          class:is-selected={idx === selectedIndex}
          onclick={() => onSelect(item)}
          onmouseenter={() => (selectedIndex = idx)}
          role="option"
          aria-selected={idx === selectedIndex}
        >
          <div class="icon-wrap">
            {#if item.id.startsWith('h')}
              <Icons name="heading" size={14} />
            {:else if item.id === 'bullet'}
              <Icons name="list-bullet" size={14} />
            {:else if item.id === 'numbered'}
              <Icons name="list-number" size={14} />
            {:else if item.id === 'task'}
              <Icons name="list-task" size={14} />
            {:else if item.id === 'code'}
              <Icons name="code" size={14} />
            {:else if item.id === 'quote'}
              <Icons name="quote" size={14} />
            {:else if item.id === 'callout'}
              <Icons name="callout" size={14} />
            {:else if item.id === 'table'}
              <Icons name="table" size={14} />
            {:else if item.id === 'divider'}
              <Icons name="divider" size={14} />
            {/if}
          </div>
          <div class="item-text">
            <span class="item-label">{item.label}</span>
            <span class="item-desc">{item.description}</span>
          </div>
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .aura-slash-menu {
    position: fixed;
    z-index: 1000;
    width: 270px;
    max-height: 320px;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border);
    border-radius: 6px;
    box-shadow: 0 10px 25px -5px rgba(0, 0, 0, 0.4), 0 8px 10px -6px rgba(0, 0, 0, 0.3);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    animation: fadeIn 0.12s cubic-bezier(0.16, 1, 0.3, 1);
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .menu-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--aura-border-subtle);
    font-size: 0.68rem;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--aura-text-faint);
  }

  .menu-title {
    color: var(--aura-text-muted);
  }

  .menu-list {
    overflow-y: auto;
    padding: 0.3rem;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 0.65rem;
    width: 100%;
    padding: 0.4rem 0.55rem;
    border-radius: 4px;
    background: transparent;
    border: none;
    color: var(--aura-text);
    text-align: left;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.1s ease;
  }

  .menu-item.is-selected {
    background: var(--aura-surface-active);
  }

  .icon-wrap {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 4px;
    background: var(--aura-surface-hover);
    color: var(--aura-accent);
    flex-shrink: 0;
  }

  .item-text {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .item-label {
    font-size: 0.82rem;
    font-weight: 500;
    color: var(--aura-text);
    line-height: 1.25;
  }

  .item-desc {
    font-size: 0.7rem;
    color: var(--aura-text-muted);
    line-height: 1.2;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
