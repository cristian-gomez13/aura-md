<script lang="ts">
  import Icons from './Icons.svelte';
  import type { ExportFormat } from './ipc';
  import { browseDialog } from './ipc';

  interface Props {
    open: boolean;
    initialFormat?: ExportFormat;
    documentTitle: string;
    onClose: () => void;
    onExport: (format: ExportFormat, title: string, customPath?: string | null) => Promise<void>;
  }

  let {
    open = false,
    initialFormat = 'pdf',
    documentTitle = 'Untitled Document',
    onClose,
    onExport,
  }: Props = $props();

  let selectedFormat = $state<ExportFormat>('pdf');
  let titleInput = $state('');
  let customOutputPath = $state<string | null>(null);
  let isExporting = $state(false);

  $effect(() => {
    if (open) {
      selectedFormat = initialFormat;
      titleInput = documentTitle;
      customOutputPath = null;
    }
  });

  const FORMAT_OPTIONS: { id: ExportFormat; title: string; desc: string; ext: string }[] = [
    {
      id: 'pdf',
      title: 'Styled PDF Document',
      desc: 'Pixel-perfect typography, page budgeting, and embedded theme styles',
      ext: '.pdf',
    },
    {
      id: 'html',
      title: 'Standalone HTML5',
      desc: 'Self-contained single file with inlined responsive styles and print CSS',
      ext: '.html',
    },
    {
      id: 'docx',
      title: 'Microsoft Word DOCX',
      desc: 'Clean OpenXML document with formatted headings, lists, and shaded code blocks',
      ext: '.docx',
    },
    {
      id: 'epub',
      title: 'eBook Package EPUB 3',
      desc: 'Standard eBook format with navigation map and reader-adapted CSS',
      ext: '.epub',
    },
    {
      id: 'slides',
      title: 'Interactive Presentation Slides',
      desc: 'Presentation deck with arrow key navigation, fullscreen mode, and slide progress',
      ext: '.html',
    },
  ];

  async function handleBrowseOutput() {
    try {
      const picked = await browseDialog('save');
      if (picked) {
        customOutputPath = picked;
      }
    } catch (err) {
      console.error(err);
    }
  }

  async function handleSubmit() {
    isExporting = true;
    try {
      await onExport(selectedFormat, titleInput, customOutputPath);
      onClose();
    } finally {
      isExporting = false;
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      onClose();
    }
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
    aria-label="Export Document"
    tabindex="-1"
    onkeydown={(e) => e.key === 'Escape' && onClose()}
  >
    <div class="aura-modal-box">
      <div class="modal-header">
        <div class="header-title">
          <Icons name="export" size={16} />
          <h3>Universal Themed Exporter</h3>
        </div>
        <button type="button" class="close-btn" onclick={onClose} aria-label="Close">
          <Icons name="x" size={14} />
        </button>
      </div>

      <div class="modal-body">
        <div class="field-group">
          <label for="export-title">Document Title</label>
          <input
            id="export-title"
            type="text"
            bind:value={titleInput}
            class="input-text"
            placeholder="Enter title for export header..."
          />
        </div>

        <div class="field-group">
          <span class="field-label">Select Format</span>
          <div class="format-grid">
            {#each FORMAT_OPTIONS as fmt}
              <button
                type="button"
                class="format-card"
                class:is-selected={selectedFormat === fmt.id}
                onclick={() => (selectedFormat = fmt.id)}
              >
                <div class="format-card-top">
                  <span class="fmt-title">{fmt.title}</span>
                  <span class="fmt-ext">{fmt.ext}</span>
                </div>
                <p class="fmt-desc">{fmt.desc}</p>
              </button>
            {/each}
          </div>
        </div>

        <div class="field-group">
          <span class="field-label">Destination</span>
          <div class="destination-row">
            <span class="dest-path" title={customOutputPath || 'Default user documents folder'}>
              {customOutputPath ? customOutputPath : 'Auto-generate in user document directory'}
            </span>
            <button type="button" class="btn secondary" onclick={handleBrowseOutput}>
              Browse...
            </button>
          </div>
        </div>

        <div class="theme-guarantee-note">
          <Icons name="check" size={14} />
          <span>The active theme typography and color palette are directly embedded into the export.</span>
        </div>
      </div>

      <div class="modal-footer">
        <button type="button" class="btn" onclick={onClose} disabled={isExporting}>
          Cancel
        </button>
        <button
          type="button"
          class="btn primary"
          onclick={handleSubmit}
          disabled={isExporting}
        >
          {isExporting ? 'Generating Export...' : `Export as ${selectedFormat.toUpperCase()}`}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .aura-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 2100;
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

  .aura-modal-box {
    width: 580px;
    max-width: 95vw;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border);
    border-radius: 8px;
    box-shadow: 0 20px 40px -10px rgba(0, 0, 0, 0.5);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .modal-header {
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
    gap: 0.5rem;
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

  .modal-body {
    padding: 1.25rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    max-height: 70vh;
    overflow-y: auto;
  }

  .field-group {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .field-group label,
  .field-label {
    font-size: 0.78rem;
    font-weight: 600;
    color: var(--aura-text-muted);
    letter-spacing: 0.02em;
  }

  .input-text {
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.5rem 0.75rem;
    border-radius: 5px;
    font-size: 0.88rem;
    font-family: inherit;
    outline: none;
  }

  .input-text:focus {
    border-color: var(--aura-accent);
  }

  .format-grid {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .format-card {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    padding: 0.65rem 0.85rem;
    border-radius: 6px;
    border: 1px solid var(--aura-border-subtle);
    background: var(--aura-surface-hover);
    color: var(--aura-text);
    text-align: left;
    cursor: pointer;
    font-family: inherit;
    transition: all 0.1s ease;
  }

  .format-card:hover {
    border-color: var(--aura-border);
  }

  .format-card.is-selected {
    border-color: var(--aura-accent);
    background: var(--aura-surface-active);
  }

  .format-card-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .fmt-title {
    font-size: 0.86rem;
    font-weight: 600;
    color: var(--aura-text);
  }

  .fmt-ext {
    font-size: 0.72rem;
    font-family: var(--aura-font-mono);
    color: var(--aura-text-muted);
    background: var(--aura-surface);
    padding: 0.1rem 0.35rem;
    border-radius: 3px;
  }

  .fmt-desc {
    margin: 0;
    font-size: 0.75rem;
    color: var(--aura-text-muted);
    line-height: 1.3;
  }

  .destination-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    background: var(--aura-bg);
    padding: 0.35rem 0.65rem;
    border-radius: 5px;
    border: 1px solid var(--aura-border);
  }

  .dest-path {
    flex: 1;
    font-size: 0.8rem;
    color: var(--aura-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .theme-guarantee-note {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.75rem;
    color: var(--aura-text-muted);
    background: var(--aura-surface-hover);
    padding: 0.5rem 0.75rem;
    border-radius: 5px;
    border-left: 2px solid var(--aura-accent);
  }

  .modal-footer {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 0.5rem;
    padding: 0.85rem 1.25rem;
    border-top: 1px solid var(--aura-border);
    background: var(--aura-surface);
  }

  .btn {
    background: var(--aura-surface-hover);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.45rem 0.9rem;
    border-radius: 5px;
    font-size: 0.82rem;
    font-weight: 500;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.1s ease;
  }

  .btn:hover:not(:disabled) {
    background: var(--aura-surface-active);
  }

  .btn.primary {
    background: var(--aura-accent);
    color: var(--aura-accent-fg);
    border-color: var(--aura-accent);
    font-weight: 600;
  }

  .btn.primary:hover:not(:disabled) {
    opacity: 0.92;
  }

  .btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
</style>
