<script lang="ts">
  import Icons from './Icons.svelte';
  import SlashMenu from './SlashMenu.svelte';
  import type { EditorViewMode, SlashMenuItem, UserSettings } from './types';
  import {
    parseMarkdownBlocks,
    renderInlineMarkdown,
    serializeHtmlToMarkdown,
    toggleTaskInMarkdown,
    type MarkdownBlock,
  } from './markdown';

  interface Props {
    content: string;
    viewMode: EditorViewMode;
    zenMode: boolean;
    settings?: UserSettings;
    onChange: (newContent: string) => void;
  }

  let {
    content = '',
    viewMode = 'live',
    zenMode = false,
    settings,
    onChange,
  }: Props = $props();

  // Active sync state in split mode
  let activeSyncLine = $state<number | null>(null);
  let textareaRef = $state<HTMLTextAreaElement | null>(null);
  let renderedPaneRef = $state<HTMLDivElement | null>(null);

  // Active live editing block tracking (prevents re-render caret jumps)
  let activeEditingBlockId = $state<string | null>(null);

  // Slash menu state
  let slashMenuVisible = $state(false);
  let slashQuery = $state('');
  let slashCoords = $state({ x: 200, y: 200 });
  let slashLineIndex = $state<number | null>(null);
  let slashMenuComponent = $state<ReturnType<typeof SlashMenu> | null>(null);

  let blocks = $derived(parseMarkdownBlocks(content));

  function getLineOffsets(text: string): { start: number; end: number }[] {
    const lines = text.split('\n');
    const offsets: { start: number; end: number }[] = [];
    let curr = 0;
    for (let i = 0; i < lines.length; i++) {
      offsets.push({ start: curr, end: curr + lines[i].length });
      curr += lines[i].length + 1; // +1 for newline
    }
    return offsets;
  }

  function handleRawInput(e: Event) {
    const target = e.target as HTMLTextAreaElement;
    onChange(target.value);
    checkForSlashCommand(target);
  }

  function checkForSlashCommand(el: HTMLTextAreaElement) {
    const cursorPos = el.selectionStart;
    const textBefore = el.value.slice(0, cursorPos);
    const lastNewline = textBefore.lastIndexOf('\n');
    const currentLine = textBefore.slice(lastNewline + 1);

    if (currentLine.startsWith('/')) {
      const q = currentLine.slice(1);
      slashQuery = q;
      slashLineIndex = textBefore.split('\n').length - 1;

      const rect = el.getBoundingClientRect();
      const lineCount = textBefore.split('\n').length;
      const lineHeight = 24;
      const topOffset = Math.min(lineCount * lineHeight + 40, rect.height - 120);

      slashCoords = {
        x: rect.left + 30,
        y: rect.top + topOffset,
      };
      slashMenuVisible = true;
    } else {
      slashMenuVisible = false;
    }
  }

  function handleSlashSelect(item: SlashMenuItem) {
    const lines = content.split('\n');
    const lineIdx = slashLineIndex ?? 0;
    if (lineIdx >= 0 && lineIdx < lines.length) {
      lines[lineIdx] = item.snippet;
      const newText = lines.join('\n');
      onChange(newText);
    }
    slashMenuVisible = false;

    setTimeout(() => {
      textareaRef?.focus();
    }, 50);
  }

  function handleTaskToggle(lineIndex: number) {
    const updated = toggleTaskInMarkdown(content, lineIndex);
    onChange(updated);
  }

  function copyCodeSnippet(code: string) {
    navigator.clipboard?.writeText(code);
  }

  /**
   * Bi-Directional Live Block Editing:
   * When user edits directly inside a rendered formatted block in Split View,
   * serialize the HTML back to Markdown and update the underlying raw buffer.
   */
  function handleLiveBlockInput(block: MarkdownBlock, e: Event) {
    const target = e.target as HTMLElement;
    const serializedText = serializeHtmlToMarkdown(target.innerHTML);
    const lines = content.split('\n');

    let newLine = serializedText;
    if (block.type === 'heading') {
      newLine = `${'#'.repeat(block.level || 1)} ${serializedText}`;
    } else if (block.type === 'task') {
      newLine = `- [${block.taskChecked ? 'x' : ' '}] ${serializedText}`;
    } else if (block.type === 'bullet') {
      newLine = `- ${serializedText}`;
    } else if (block.type === 'numbered') {
      const numPrefix = block.raw.match(/^\s*(\d+\.)/)?.[1] || '1.';
      newLine = `${numPrefix} ${serializedText}`;
    } else if (block.type === 'quote') {
      newLine = `> ${serializedText}`;
    } else if (block.type === 'callout') {
      newLine = `> [!${(block.calloutType || 'NOTE').toUpperCase()}]\n> ${serializedText}`;
    }

    // Replace the block lines
    lines.splice(block.lineStart, block.lineEnd - block.lineStart + 1, newLine);
    const updated = lines.join('\n');
    activeEditingBlockId = block.id;
    onChange(updated);
  }

  /**
   * Selection Synchronizer for Split View:
   * Clicking any block in the live rendered pane highlights and selects the raw markdown!
   */
  function handleBlockSelectInSplit(block: MarkdownBlock) {
    if (viewMode !== 'split' || !textareaRef) return;

    activeSyncLine = block.lineStart;
    const offsets = getLineOffsets(content);

    if (block.lineStart >= 0 && block.lineStart < offsets.length) {
      const start = offsets[block.lineStart].start;
      const endLine = Math.min(block.lineEnd, offsets.length - 1);
      const end = offsets[endLine].end;

      textareaRef.focus();
      textareaRef.setSelectionRange(start, end);

      const lineCount = offsets.length;
      const scrollRatio = block.lineStart / Math.max(1, lineCount);
      textareaRef.scrollTop = Math.max(0, scrollRatio * textareaRef.scrollHeight - 80);
    }
  }

  /**
   * Text selection synchronizer:
   * If user drags to select text in the live view, find and select that text in raw view.
   */
  function handleLiveMouseUp() {
    if (viewMode !== 'split' || !textareaRef) return;

    const sel = window.getSelection();
    if (!sel || sel.isCollapsed) return;

    const selectedText = sel.toString().trim();
    if (!selectedText) return;

    const anchorNode = sel.anchorNode;
    const blockEl = (anchorNode instanceof Element ? anchorNode : anchorNode?.parentElement)?.closest('[data-line-start]');
    const lineStartAttr = blockEl?.getAttribute('data-line-start');

    let searchOffset = 0;
    if (lineStartAttr !== null && lineStartAttr !== undefined) {
      const lineStart = parseInt(lineStartAttr, 10);
      const offsets = getLineOffsets(content);
      if (lineStart >= 0 && lineStart < offsets.length) {
        searchOffset = offsets[lineStart].start;
      }
    }

    let matchIdx = content.indexOf(selectedText, searchOffset);
    if (matchIdx === -1) {
      matchIdx = content.indexOf(selectedText);
    }

    if (matchIdx !== -1) {
      textareaRef.focus();
      textareaRef.setSelectionRange(matchIdx, matchIdx + selectedText.length);
    }
  }

  function handleEditorKeyDown(e: KeyboardEvent) {
    if (slashMenuVisible && slashMenuComponent) {
      const handled = slashMenuComponent.handleKeyDown(e);
      if (handled) return;
    }

    // Markdown inline shortcuts in raw / split
    if ((e.ctrlKey || e.metaKey) && textareaRef) {
      const start = textareaRef.selectionStart;
      const end = textareaRef.selectionEnd;
      const selected = content.slice(start, end);

      if (e.key === 'b' || e.key === 'B') {
        e.preventDefault();
        const replacement = `**${selected || 'bold text'}**`;
        const updated = content.slice(0, start) + replacement + content.slice(end);
        onChange(updated);
        setTimeout(() => {
          textareaRef?.setSelectionRange(start + 2, start + 2 + (selected.length || 9));
        }, 10);
      } else if (e.key === 'i' || e.key === 'I') {
        e.preventDefault();
        const replacement = `*${selected || 'italic text'}*`;
        const updated = content.slice(0, start) + replacement + content.slice(end);
        onChange(updated);
        setTimeout(() => {
          textareaRef?.setSelectionRange(start + 1, start + 1 + (selected.length || 11));
        }, 10);
      } else if (e.key === 'k' || e.key === 'K') {
        e.preventDefault();
        const replacement = `[${selected || 'link text'}](https://)`;
        const updated = content.slice(0, start) + replacement + content.slice(end);
        onChange(updated);
      }
    }

    if (e.key === 'Escape' && slashMenuVisible) {
      slashMenuVisible = false;
    }
  }
</script>

<svelte:window onkeydown={handleEditorKeyDown} onmouseup={handleLiveMouseUp} />

<div
  class="aura-editor-container {viewMode}"
  class:is-zen={zenMode}
  role="region"
  aria-label="Markdown Workspace"
>
  {#if viewMode === 'live'}
    <!-- 1. LIVE VIEW: PURE READ-ONLY RENDERED DOCUMENT WITHOUT RAW SYMBOLS -->
    <div class="live-scroll-wrapper">
      <div
        class="editor-content-canvas live-document"
        style="max-width: {settings?.maxWidth || '72ch'}; font-size: {settings?.fontSize || '16px'}; line-height: {settings?.lineHeight || '1.7'};"
      >
        <div class="rendered-blocks">
          {#each blocks as block}
            {#if block.type === 'heading'}
              <!-- Completely stripped raw '#' annotations for clean typography -->
              <div class="block-wrapper heading-block h{block.level}">
                <span class="heading-text">
                  {@html renderInlineMarkdown(block.raw.replace(/^#{1,6}\s+/, ''))}
                </span>
              </div>
            {:else if block.type === 'task'}
              <div class="block-wrapper task-block">
                <button
                  type="button"
                  class="aura-task-btn"
                  class:is-checked={block.taskChecked}
                  onclick={() => handleTaskToggle(block.lineStart)}
                  role="checkbox"
                  aria-checked={block.taskChecked}
                  title={block.taskChecked ? 'Completed (click to uncheck)' : 'Incomplete (click to complete)'}
                >
                  {#if block.taskChecked}
                    <Icons name="check" size={10} />
                  {/if}
                </button>
                <span class="task-text" class:is-checked={block.taskChecked}>
                  {@html renderInlineMarkdown(block.raw.replace(/^\s*[-*]\s+\[[ xX]\]\s+/, ''))}
                </span>
              </div>
            {:else if block.type === 'bullet'}
              <div class="block-wrapper bullet-block">
                <span class="bullet-dot" aria-hidden="true">•</span>
                <span class="bullet-text">
                  {@html renderInlineMarkdown(block.raw.replace(/^\s*[-*]\s+/, ''))}
                </span>
              </div>
            {:else if block.type === 'numbered'}
              <div class="block-wrapper numbered-block">
                <span class="number-label">{block.raw.match(/^\s*(\d+\.)/)?.[1] || '1.'}</span>
                <span class="numbered-text">
                  {@html renderInlineMarkdown(block.raw.replace(/^\s*\d+\.\s+/, ''))}
                </span>
              </div>
            {:else if block.type === 'callout'}
              <div class="block-wrapper callout-block {block.calloutType}">
                <div class="callout-header">
                  <Icons name="callout" size={14} />
                  <span class="callout-title">{block.calloutTitle || block.calloutType?.toUpperCase()}</span>
                </div>
                <div class="callout-content">
                  {@html renderInlineMarkdown(block.code || '')}
                </div>
              </div>
            {:else if block.type === 'quote'}
              <div class="block-wrapper quote-block">
                <div class="quote-bar"></div>
                <div class="quote-text">
                  {@html renderInlineMarkdown(block.code || '')}
                </div>
              </div>
            {:else if block.type === 'code'}
              <div class="block-wrapper code-fence-block">
                <div class="code-fence-header">
                  <span class="code-lang">{block.language || 'text'}</span>
                  <button
                    type="button"
                    class="copy-btn"
                    onclick={() => copyCodeSnippet(block.code || '')}
                    title="Copy code to clipboard"
                  >
                    <Icons name="copy" size={12} />
                    <span>Copy</span>
                  </button>
                </div>
                <pre class="code-fence-pre"><code>{block.code}</code></pre>
              </div>
            {:else if block.type === 'table'}
              <div class="block-wrapper table-block">
                <table class="aura-table">
                  {#if block.tableHeaders}
                    <thead>
                      <tr>
                        {#each block.tableHeaders as head}
                          <th>{head}</th>
                        {/each}
                      </tr>
                    </thead>
                  {/if}
                  {#if block.tableRows}
                    <tbody>
                      {#each block.tableRows as row}
                        <tr>
                          {#each row as cell}
                            <td>{@html renderInlineMarkdown(cell)}</td>
                          {/each}
                        </tr>
                      {/each}
                    </tbody>
                  {/if}
                </table>
              </div>
            {:else if block.type === 'divider'}
              <div class="block-wrapper divider-block">
                <hr class="aura-hr" />
              </div>
            {:else if block.type === 'empty'}
              <div class="block-wrapper empty-line-block">
                <span>&nbsp;</span>
              </div>
            {:else}
              <div class="block-wrapper paragraph-block">
                <p>{@html renderInlineMarkdown(block.raw)}</p>
              </div>
            {/if}
          {/each}
        </div>
      </div>
    </div>

  {:else if viewMode === 'split'}
    <!-- 2. SPLIT VIEW: BI-DIRECTIONAL EDITING IN BOTH RAW & LIVE PANES -->
    <div class="split-view-container">
      <!-- Left Pane: Raw Editor -->
      <div class="split-pane pane-raw">
        <textarea
          bind:this={textareaRef}
          value={content}
          oninput={handleRawInput}
          class="raw-markdown-editor"
          placeholder="Type markdown here..."
          spellcheck="false"
        ></textarea>
      </div>

      <div class="split-divider" aria-hidden="true"></div>

      <!-- Right Pane: Live View with Bi-Directional In-Place Editing & Selection Sync -->
      <div
        class="split-pane pane-rendered"
        bind:this={renderedPaneRef}
        role="region"
        aria-label="Bi-Directional Live Preview Pane"
      >
        <div class="split-preview-hint">
          <span>Bi-directional split: edit directly in either pane</span>
        </div>

        <div
          class="editor-content-canvas split-preview"
          style="max-width: {settings?.maxWidth || '72ch'}; font-size: {settings?.fontSize || '16px'}; line-height: {settings?.lineHeight || '1.7'};"
        >
          {#each blocks as block}
            <div
              class="sync-block-item"
              class:is-active-sync={activeSyncLine === block.lineStart}
              data-line-start={block.lineStart}
              data-line-end={block.lineEnd}
              onclick={() => handleBlockSelectInSplit(block)}
              role="button"
              tabindex="0"
              onkeydown={(e) => e.key === 'Enter' && handleBlockSelectInSplit(block)}
              title="Click to select in raw editor, or edit text directly"
            >
              {#if block.type === 'heading'}
                <div class="heading-block h{block.level}">
                  <span
                    class="heading-text live-editable"
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.raw.replace(/^#{1,6}\s+/, ''))}
                  </span>
                </div>
              {:else if block.type === 'task'}
                <div class="task-block">
                  <button
                    type="button"
                    class="aura-task-btn"
                    class:is-checked={block.taskChecked}
                    onclick={(e) => {
                      e.stopPropagation();
                      handleTaskToggle(block.lineStart);
                    }}
                    role="checkbox"
                    aria-checked={block.taskChecked}
                  >
                    {#if block.taskChecked}<Icons name="check" size={10} />{/if}
                  </button>
                  <span
                    class="task-text live-editable"
                    class:is-checked={block.taskChecked}
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.raw.replace(/^\s*[-*]\s+\[[ xX]\]\s+/, ''))}
                  </span>
                </div>
              {:else if block.type === 'bullet'}
                <div class="bullet-block">
                  <span class="bullet-dot" aria-hidden="true">•</span>
                  <span
                    class="bullet-text live-editable"
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.raw.replace(/^\s*[-*]\s+/, ''))}
                  </span>
                </div>
              {:else if block.type === 'numbered'}
                <div class="numbered-block">
                  <span class="number-label">{block.raw.match(/^\s*(\d+\.)/)?.[1] || '1.'}</span>
                  <span
                    class="numbered-text live-editable"
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.raw.replace(/^\s*\d+\.\s+/, ''))}
                  </span>
                </div>
              {:else if block.type === 'callout'}
                <div class="callout-block {block.calloutType}">
                  <div class="callout-header">
                    <Icons name="callout" size={14} />
                    <span class="callout-title">{block.calloutTitle || block.calloutType?.toUpperCase()}</span>
                  </div>
                  <div
                    class="callout-content live-editable"
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.code || '')}
                  </div>
                </div>
              {:else if block.type === 'quote'}
                <div class="quote-block">
                  <div class="quote-bar"></div>
                  <div
                    class="quote-text live-editable"
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.code || '')}
                  </div>
                </div>
              {:else if block.type === 'code'}
                <div class="code-fence-block">
                  <div class="code-fence-header">
                    <span class="code-lang">{block.language || 'text'}</span>
                    <button
                      type="button"
                      class="copy-btn"
                      onclick={(e) => {
                        e.stopPropagation();
                        copyCodeSnippet(block.code || '');
                      }}
                    >
                      <Icons name="copy" size={12} />
                      <span>Copy</span>
                    </button>
                  </div>
                  <pre class="code-fence-pre"><code>{block.code}</code></pre>
                </div>
              {:else if block.type === 'table'}
                <div class="table-block">
                  <table class="aura-table">
                    {#if block.tableHeaders}
                      <thead><tr>{#each block.tableHeaders as head}<th>{head}</th>{/each}</tr></thead>
                    {/if}
                    {#if block.tableRows}
                      <tbody>
                        {#each block.tableRows as row}
                          <tr>{#each row as cell}<td>{@html renderInlineMarkdown(cell)}</td>{/each}</tr>
                        {/each}
                      </tbody>
                    {/if}
                  </table>
                </div>
              {:else if block.type === 'divider'}
                <hr class="aura-hr" />
              {:else if block.type === 'empty'}
                <div class="empty-line-block"><span>&nbsp;</span></div>
              {:else}
                <div class="paragraph-block">
                  <p
                    class="paragraph-text live-editable"
                    contenteditable="true"
                    spellcheck="false"
                    oninput={(e) => handleLiveBlockInput(block, e)}
                    onfocus={() => (activeEditingBlockId = block.id)}
                    onblur={() => (activeEditingBlockId = null)}
                  >
                    {@html renderInlineMarkdown(block.raw)}
                  </p>
                </div>
              {/if}
            </div>
          {/each}
        </div>
      </div>
    </div>

  {:else}
    <!-- 3. RAW SOURCE MODE -->
    <div class="raw-view-wrapper">
      <div class="raw-canvas" style="max-width: {settings?.maxWidth === '100%' ? '100%' : '84ch'};">
        <textarea
          bind:this={textareaRef}
          value={content}
          oninput={handleRawInput}
          class="raw-markdown-editor full"
          placeholder="Type markdown..."
          spellcheck="false"
        ></textarea>
      </div>
    </div>
  {/if}

  <!-- Floating Slash Command Menu -->
  <SlashMenu
    bind:this={slashMenuComponent}
    visible={slashMenuVisible}
    query={slashQuery}
    x={slashCoords.x}
    y={slashCoords.y}
    onSelect={handleSlashSelect}
    onClose={() => (slashMenuVisible = false)}
  />
</div>

<style>
  .aura-editor-container {
    flex: 1;
    display: flex;
    flex-direction: column;
    background: var(--aura-bg);
    overflow: hidden;
    position: relative;
  }

  .live-scroll-wrapper,
  .raw-view-wrapper {
    flex: 1;
    overflow-y: auto;
    display: flex;
    justify-content: center;
    padding: 2.5rem 1.5rem 6rem 1.5rem;
  }

  .editor-content-canvas {
    width: 100%;
    font-family: var(--aura-font-body);
    color: var(--aura-text);
    position: relative;
    user-select: text;
  }

  .rendered-blocks {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .block-wrapper {
    border-radius: 4px;
    padding: 0.2rem 0.4rem;
    margin: 0 -0.4rem;
  }

  /* Headings: Clean typography with zero # hashes */
  .heading-block {
    display: flex;
    align-items: baseline;
    font-family: var(--aura-font-heading);
    color: var(--aura-text);
    font-weight: 700;
    line-height: 1.25;
    letter-spacing: -0.02em;
    margin-top: 1.4rem;
    margin-bottom: 0.3rem;
  }

  .heading-block.h1 {
    font-size: 2rem;
    border-bottom: 1px solid var(--aura-border-subtle);
    padding-bottom: 0.45rem;
    margin-top: 1.6rem;
  }

  .heading-block.h2 {
    font-size: 1.55rem;
    margin-top: 1.35rem;
  }

  .heading-block.h3 {
    font-size: 1.25rem;
    margin-top: 1.1rem;
  }

  .heading-block.h4 {
    font-size: 1.1rem;
  }

  /* Single custom task button */
  .task-block {
    display: flex;
    align-items: baseline;
    gap: 0.65rem;
    padding: 0.25rem 0;
  }

  .aura-task-btn {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    border: 1.5px solid var(--aura-border);
    background: var(--aura-surface);
    color: var(--aura-accent-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    margin: 0;
    flex-shrink: 0;
    transform: translateY(2px);
    transition: all 0.12s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .aura-task-btn:hover {
    border-color: var(--aura-accent);
    background: var(--aura-surface-hover);
  }

  .aura-task-btn.is-checked {
    background: var(--aura-accent);
    border-color: var(--aura-accent);
    color: var(--aura-accent-fg);
  }

  .task-text {
    line-height: 1.5;
    color: var(--aura-text);
    transition: color 0.1s ease;
  }

  .task-text.is-checked {
    text-decoration: line-through;
    text-decoration-color: var(--aura-text-faint);
    color: var(--aura-text-faint);
  }

  /* Bullet & Numbered lists */
  .bullet-block,
  .numbered-block {
    display: flex;
    align-items: baseline;
    gap: 0.65rem;
    padding: 0.15rem 0;
  }

  .bullet-dot,
  .number-label {
    color: var(--aura-accent);
    font-weight: 600;
    flex-shrink: 0;
    user-select: none;
  }

  .number-label {
    font-family: var(--aura-font-mono);
    font-size: 0.85em;
  }

  /* Blockquote & Callouts */
  .quote-block {
    display: flex;
    gap: 0.85rem;
    background: var(--aura-quote-bg);
    padding: 0.75rem 1rem;
    border-radius: 4px;
    margin: 0.75rem 0;
  }

  .quote-bar {
    width: 3px;
    background: var(--aura-quote-bar);
    border-radius: 2px;
    flex-shrink: 0;
  }

  .quote-text {
    font-style: italic;
    color: var(--aura-text-muted);
  }

  .callout-block {
    background: var(--aura-surface);
    border: 1px solid var(--aura-border);
    border-left: 3px solid var(--aura-accent);
    border-radius: 6px;
    padding: 0.85rem 1.1rem;
    margin: 0.85rem 0;
  }

  .callout-block.tip {
    border-left-color: #a6e3a1;
  }

  .callout-block.warning {
    border-left-color: #f9e2af;
  }

  .callout-block.caution {
    border-left-color: #f38ba8;
  }

  .callout-header {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    font-size: 0.8rem;
    font-weight: 700;
    letter-spacing: 0.05em;
    color: var(--aura-text);
    margin-bottom: 0.35rem;
  }

  .callout-content {
    font-size: 0.95rem;
    color: var(--aura-text-muted);
  }

  /* Code Blocks */
  .code-fence-block {
    background: var(--aura-code-bg);
    border: 1px solid var(--aura-code-border);
    border-radius: 6px;
    overflow: hidden;
    margin: 0.95rem 0;
  }

  .code-fence-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.4rem 0.85rem;
    background: var(--aura-surface);
    border-bottom: 1px solid var(--aura-code-border);
    font-size: 0.72rem;
    font-family: var(--aura-font-mono);
    color: var(--aura-text-muted);
  }

  .copy-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-faint);
    display: flex;
    align-items: center;
    gap: 0.35rem;
    cursor: pointer;
    font-family: inherit;
    font-size: 0.72rem;
    padding: 0.15rem 0.4rem;
    border-radius: 3px;
  }

  .copy-btn:hover {
    color: var(--aura-text);
    background: var(--aura-surface-hover);
  }

  .code-fence-pre {
    margin: 0;
    padding: 1rem;
    overflow-x: auto;
    font-family: var(--aura-font-mono);
    font-size: 0.88rem;
    line-height: 1.5;
    color: var(--aura-text);
  }

  /* Tables */
  .table-block {
    overflow-x: auto;
    margin: 0.95rem 0;
  }

  .aura-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.92rem;
    border: 1px solid var(--aura-border);
  }

  .aura-table th,
  .aura-table td {
    padding: 0.55rem 0.9rem;
    border: 1px solid var(--aura-border);
    text-align: left;
  }

  .aura-table th {
    background: var(--aura-surface);
    font-weight: 600;
  }

  .aura-table tr:nth-child(even) td {
    background: var(--aura-table-stripe);
  }

  .aura-hr {
    border: none;
    height: 1px;
    background: var(--aura-border);
    margin: 1.6rem 0;
  }

  .empty-line-block {
    height: 1.5rem;
  }

  .paragraph-block p {
    margin: 0;
  }

  /* Live-Editable Blocks in Split View */
  .live-editable {
    outline: none;
    border-radius: 2px;
    padding: 1px 3px;
    transition: background 0.1s ease;
  }

  .live-editable:focus {
    background: var(--aura-surface-active);
    box-shadow: 0 0 0 1px var(--aura-border);
  }

  /* Split View */
  .split-view-container {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .split-pane {
    flex: 1;
    overflow-y: auto;
    padding: 1.5rem;
  }

  .split-divider {
    width: 1px;
    background: var(--aura-border);
    flex-shrink: 0;
  }

  .split-preview-hint {
    font-size: 0.7rem;
    color: var(--aura-text-faint);
    padding: 0.2rem 0.5rem;
    background: var(--aura-surface);
    border-radius: 4px;
    border: 1px solid var(--aura-border-subtle);
    display: inline-block;
    margin-bottom: 1rem;
    user-select: none;
  }

  .sync-block-item {
    border-radius: 4px;
    padding: 0.2rem 0.5rem;
    margin: 0 -0.5rem 0.35rem -0.5rem;
    cursor: text;
    border: 1px solid transparent;
    transition: all 0.1s ease;
  }

  .sync-block-item:hover {
    border-color: var(--aura-border-subtle);
  }

  .sync-block-item.is-active-sync {
    background: var(--aura-surface-hover);
    border-color: var(--aura-border);
  }

  .raw-markdown-editor {
    width: 100%;
    height: 100%;
    background: transparent;
    border: none;
    outline: none;
    resize: none;
    font-family: var(--aura-font-mono);
    font-size: 0.92rem;
    line-height: 1.65;
    color: var(--aura-text);
  }

  .raw-markdown-editor.full {
    margin: 0 auto;
    display: block;
    height: 85vh;
  }

  .raw-canvas {
    width: 100%;
  }

  :global(.aura-inline-code) {
    background: var(--aura-code-bg);
    border: 1px solid var(--aura-code-border);
    padding: 0.15rem 0.4rem;
    border-radius: 4px;
    font-family: var(--aura-font-mono);
    font-size: 0.85em;
    color: var(--aura-accent);
  }

  :global(.aura-link) {
    color: var(--aura-accent);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
</style>
