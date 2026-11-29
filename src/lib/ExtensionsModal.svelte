<script lang="ts">
  import Icons from './Icons.svelte';
  import {
    listInstalledPlugins,
    saveInstalledPlugin,
    deleteInstalledPlugin,
    listInstalledThemes,
    saveInstalledTheme,
    deleteInstalledTheme,
    getTemplateCatalog,
    installTemplate,
    type PluginManifest,
    type CustomTheme,
    type TemplateCatalog,
    type TemplateItem,
  } from './ipc';

  interface Props {
    open: boolean;
    onClose: () => void;
    onApplyCustomTheme?: (cssVars: string, name: string) => void;
    onToast?: (message: string, type?: 'info' | 'success' | 'warning' | 'error') => void;
  }

  let {
    open = false,
    onClose,
    onApplyCustomTheme,
    onToast,
  }: Props = $props();

  type ExtensionTab = 'themes' | 'plugins';
  let activeTab = $state<ExtensionTab>('themes');

  let loading = $state<boolean>(false);
  let catalog = $state<TemplateCatalog>({ plugins: [], themes: [] });
  let installedThemes = $state<CustomTheme[]>([]);
  let installedPlugins = $state<PluginManifest[]>([]);

  // New Theme Builder Form
  let newThemeName = $state<string>('');
  let newThemeIsDark = $state<boolean>(true);
  let newThemeCss = $state<string>(`--aura-bg: #1e1e2e;
--aura-surface: #282a36;
--aura-border: #44475a;
--aura-text: #f8f8f2;
--aura-text-muted: #bd93f9;
--aura-accent: #ff79c6;
--aura-accent-fg: #282a36;`);

  // Load catalog and installed extensions when modal opens
  $effect(() => {
    if (open) {
      loadAll();
    }
  });

  async function loadAll() {
    loading = true;
    try {
      const [cat, themes, plugins] = await Promise.all([
        getTemplateCatalog().catch(() => ({ plugins: [], themes: [] })),
        listInstalledThemes().catch(() => []),
        listInstalledPlugins().catch(() => []),
      ]);
      catalog = cat;
      installedThemes = themes;
      installedPlugins = plugins;
    } catch (err: any) {
      onToast?.(err?.message || 'Failed to load extensions', 'error');
    } finally {
      loading = false;
    }
  }

  async function handleInstallTemplate(kind: 'theme' | 'plugin', template: TemplateItem) {
    try {
      await installTemplate(kind, template.id);
      onToast?.(`Installed "${template.name}" successfully!`, 'success');
      await loadAll();
    } catch (err: any) {
      onToast?.(err?.message || `Failed to install ${template.name}`, 'error');
    }
  }

  async function handleDeleteTheme(themeId: string, name: string) {
    try {
      await deleteInstalledTheme(themeId);
      onToast?.(`Deleted theme "${name}"`, 'info');
      await loadAll();
    } catch (err: any) {
      onToast?.(err?.message || 'Failed to delete theme', 'error');
    }
  }

  async function handleTogglePlugin(plugin: PluginManifest) {
    try {
      const updated = { ...plugin, enabled: !plugin.enabled };
      await saveInstalledPlugin(updated);
      onToast?.(`Plugin "${plugin.name}" ${updated.enabled ? 'enabled' : 'disabled'}`, 'info');
      await loadAll();
    } catch (err: any) {
      onToast?.(err?.message || 'Failed to update plugin', 'error');
    }
  }

  async function handleDeletePlugin(pluginId: string, name: string) {
    try {
      await deleteInstalledPlugin(pluginId);
      onToast?.(`Deleted plugin "${name}"`, 'info');
      await loadAll();
    } catch (err: any) {
      onToast?.(err?.message || 'Failed to delete plugin', 'error');
    }
  }

  async function handleSaveCustomTheme() {
    if (!newThemeName.trim()) {
      onToast?.('Please enter a theme name', 'warning');
      return;
    }

    const id = newThemeName.toLowerCase().replace(/[^a-z0-9]/g, '-');
    const customTheme: CustomTheme = {
      id,
      name: newThemeName.trim(),
      description: 'User-created custom CSS theme',
      is_dark: newThemeIsDark,
      css_variables: newThemeCss.trim(),
      author: 'You',
      created_at: Date.now(),
    };

    try {
      await saveInstalledTheme(customTheme);
      onToast?.(`Saved custom theme "${customTheme.name}"`, 'success');
      newThemeName = '';
      await loadAll();
    } catch (err: any) {
      onToast?.(err?.message || 'Failed to save custom theme', 'error');
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') onClose();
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
    aria-label="Extensions Marketplace & Manager"
    tabindex="-1"
    onkeydown={(e) => e.key === 'Escape' && onClose()}
  >
    <div class="aura-extensions-box">
      <!-- Modal Header -->
      <div class="modal-header">
        <div class="header-title">
          <Icons name="puzzle" size={16} />
          <h3>Extensions & Themes</h3>
        </div>
        <div class="header-tabs">
          <button
            type="button"
            class="tab-btn"
            class:is-active={activeTab === 'themes'}
            onclick={() => (activeTab = 'themes')}
          >
            <Icons name="palette" size={13} />
            <span>Themes</span>
            <span class="badge">{installedThemes.length + catalog.themes.length}</span>
          </button>
          <button
            type="button"
            class="tab-btn"
            class:is-active={activeTab === 'plugins'}
            onclick={() => (activeTab = 'plugins')}
          >
            <Icons name="puzzle" size={13} />
            <span>Plugins</span>
            <span class="badge">{installedPlugins.length + catalog.plugins.length}</span>
          </button>
        </div>
        <button type="button" class="close-btn" onclick={onClose} aria-label="Close Extensions">
          <Icons name="x" size={14} />
        </button>
      </div>

      <!-- Modal Body -->
      <div class="modal-body">
        {#if loading}
          <div class="loading-state">
            <Icons name="refresh" size={18} />
            <span>Synchronizing extensions catalog...</span>
          </div>
        {:else if activeTab === 'themes'}
          <!-- THEMES CONTENT -->
          <div class="tab-pane">
            <!-- Community Themes Marketplace -->
            <section class="section">
              <div class="section-header">
                <h4>Community Themes Catalog</h4>
                <p>One-click downloadable palettes tailored for focus and typography.</p>
              </div>

              <div class="catalog-grid">
                {#each catalog.themes as theme}
                  {@const isInstalled = installedThemes.some((t) => t.id === theme.id)}
                  <div class="card-item">
                    <div class="card-top">
                      <div class="card-name-group">
                        <span class="card-title">{theme.name}</span>
                        <span class="tag">{theme.category}</span>
                      </div>
                      <span class="author">by {theme.author}</span>
                    </div>

                    <p class="card-desc">{theme.description}</p>

                    <div class="card-actions">
                      {#if isInstalled}
                        <span class="installed-tag">Installed</span>
                      {:else}
                        <button
                          type="button"
                          class="action-btn primary"
                          onclick={() => handleInstallTemplate('theme', theme)}
                        >
                          <Icons name="download" size={12} />
                          <span>Install</span>
                        </button>
                      {/if}
                    </div>
                  </div>
                {/each}
              </div>
            </section>

            <!-- Installed Custom Themes -->
            {#if installedThemes.length > 0}
              <section class="section">
                <div class="section-header">
                  <h4>Installed Custom Themes</h4>
                  <p>Themes saved to your local Aura MD configuration.</p>
                </div>

                <div class="installed-list">
                  {#each installedThemes as theme}
                    <div class="installed-row">
                      <div class="installed-info">
                        <span class="theme-name">{theme.name}</span>
                        <span class="mode-badge">{theme.is_dark ? 'Dark' : 'Light'}</span>
                        <span class="theme-author">{theme.author || 'Custom'}</span>
                      </div>
                      <div class="row-actions">
                        {#if onApplyCustomTheme}
                          <button
                            type="button"
                            class="action-btn"
                            onclick={() => onApplyCustomTheme(theme.css_variables, theme.name)}
                            title="Apply this theme right now"
                          >
                            <Icons name="check" size={12} />
                            <span>Apply</span>
                          </button>
                        {/if}
                        <button
                          type="button"
                          class="action-btn danger"
                          onclick={() => handleDeleteTheme(theme.id, theme.name)}
                          title="Delete theme"
                        >
                          <Icons name="trash" size={12} />
                        </button>
                      </div>
                    </div>
                  {/each}
                </div>
              </section>
            {/if}

            <!-- Custom Theme Creator -->
            <section class="section custom-creator">
              <div class="section-header">
                <h4>Create Custom Theme</h4>
                <p>Define your own palette using standard CSS custom properties.</p>
              </div>

              <div class="form-grid">
                <div class="form-row">
                  <label for="ext-theme-name" class="form-label">Theme Name</label>
                  <input
                    id="ext-theme-name"
                    type="text"
                    bind:value={newThemeName}
                    placeholder="e.g. Forest Emerald, Cyber Amber"
                    class="form-input"
                  />
                </div>

                <div class="form-row checkbox-row">
                  <label class="aura-checkbox-container">
                    <button
                      type="button"
                      class="aura-task-btn"
                      class:is-checked={newThemeIsDark}
                      onclick={() => (newThemeIsDark = !newThemeIsDark)}
                      role="checkbox"
                      aria-checked={newThemeIsDark}
                    >
                      {#if newThemeIsDark}<Icons name="check" size={10} />{/if}
                    </button>
                    <span>Dark Theme (light text on dark background)</span>
                  </label>
                </div>

                <div class="form-row">
                  <label for="ext-theme-css" class="form-label">CSS Variables</label>
                  <textarea
                    id="ext-theme-css"
                    bind:value={newThemeCss}
                    rows="6"
                    class="form-textarea code-font"
                    spellcheck="false"
                  ></textarea>
                </div>

                <div class="form-actions">
                  <button
                    type="button"
                    class="action-btn primary"
                    onclick={handleSaveCustomTheme}
                  >
                    <Icons name="save" size={13} />
                    <span>Save Custom Theme</span>
                  </button>
                </div>
              </div>
            </section>
          </div>
        {:else}
          <!-- PLUGINS CONTENT -->
          <div class="tab-pane">
            <!-- Community Plugins Marketplace -->
            <section class="section">
              <div class="section-header">
                <h4>Community Plugins Catalog</h4>
                <p>Lightweight productivity extensions with zero bloat.</p>
              </div>

              <div class="catalog-grid">
                {#each catalog.plugins as plugin}
                  {@const isInstalled = installedPlugins.some((p) => p.id === plugin.id)}
                  <div class="card-item">
                    <div class="card-top">
                      <div class="card-name-group">
                        <span class="card-title">{plugin.name}</span>
                        <span class="tag">{plugin.category}</span>
                      </div>
                      <span class="author">v{plugin.version} by {plugin.author}</span>
                    </div>

                    <p class="card-desc">{plugin.description}</p>

                    <div class="card-actions">
                      {#if isInstalled}
                        <span class="installed-tag">Installed</span>
                      {:else}
                        <button
                          type="button"
                          class="action-btn primary"
                          onclick={() => handleInstallTemplate('plugin', plugin)}
                        >
                          <Icons name="download" size={12} />
                          <span>Install</span>
                        </button>
                      {/if}
                    </div>
                  </div>
                {/each}
              </div>
            </section>

            <!-- Installed Plugins List -->
            <section class="section">
              <div class="section-header">
                <h4>Installed Plugins ({installedPlugins.length})</h4>
                <p>Manage and toggle your active editor extensions.</p>
              </div>

              {#if installedPlugins.length === 0}
                <div class="empty-hint">
                  No plugins installed yet. Pick one from the catalog above to get started.
                </div>
              {:else}
                <div class="installed-list">
                  {#each installedPlugins as plugin}
                    <div class="installed-row">
                      <div class="installed-info">
                        <span class="theme-name">{plugin.name}</span>
                        <span class="tag">v{plugin.version}</span>
                        <span class="theme-desc">{plugin.description}</span>
                      </div>
                      <div class="row-actions">
                        <button
                          type="button"
                          class="action-btn"
                          class:active-toggle={plugin.enabled}
                          onclick={() => handleTogglePlugin(plugin)}
                        >
                          <Icons name={plugin.enabled ? 'check' : 'x'} size={12} />
                          <span>{plugin.enabled ? 'Enabled' : 'Disabled'}</span>
                        </button>
                        <button
                          type="button"
                          class="action-btn danger"
                          onclick={() => handleDeletePlugin(plugin.id, plugin.name)}
                          title="Uninstall plugin"
                        >
                          <Icons name="trash" size={12} />
                        </button>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </section>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .aura-modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.65);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
    padding: 1.5rem;
  }

  .aura-extensions-box {
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    border-radius: 8px;
    width: 100%;
    max-width: 820px;
    max-height: 85vh;
    display: flex;
    flex-direction: column;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.4);
    overflow: hidden;
  }

  /* Header */
  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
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

  .header-tabs {
    display: flex;
    gap: 0.35rem;
    background: var(--aura-bg);
    padding: 0.2rem;
    border-radius: 6px;
    border: 1px solid var(--aura-border-subtle);
  }

  .tab-btn {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.35rem 0.75rem;
    background: transparent;
    border: none;
    border-radius: 4px;
    font-size: 0.82rem;
    font-weight: 500;
    color: var(--aura-text-muted);
    cursor: pointer;
    transition: all 0.12s ease;
  }

  .tab-btn:hover {
    color: var(--aura-text);
  }

  .tab-btn.is-active {
    background: var(--aura-surface);
    color: var(--aura-accent);
    font-weight: 600;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15);
  }

  .badge {
    font-size: 0.68rem;
    padding: 0.05rem 0.35rem;
    border-radius: 10px;
    background: var(--aura-surface-active);
    color: var(--aura-text-faint);
  }

  .tab-btn.is-active .badge {
    background: var(--aura-accent);
    color: var(--aura-accent-fg);
  }

  .close-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    cursor: pointer;
    padding: 0.35rem;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .close-btn:hover {
    color: var(--aura-text);
    background: var(--aura-surface-hover);
  }

  /* Body */
  .modal-body {
    flex: 1;
    overflow-y: auto;
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 2rem;
  }

  .loading-state {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 3rem;
    color: var(--aura-text-muted);
    font-size: 0.9rem;
  }

  .tab-pane {
    display: flex;
    flex-direction: column;
    gap: 2rem;
  }

  .section-header {
    margin-bottom: 0.9rem;
  }

  .section-header h4 {
    margin: 0 0 0.25rem 0;
    font-size: 0.92rem;
    font-weight: 600;
    color: var(--aura-text);
  }

  .section-header p {
    margin: 0;
    font-size: 0.8rem;
    color: var(--aura-text-muted);
  }

  /* Cards Grid */
  .catalog-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 0.85rem;
  }

  .card-item {
    background: var(--aura-surface);
    border: 1px solid var(--aura-border-subtle);
    border-radius: 6px;
    padding: 0.85rem;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 0.65rem;
    transition: border-color 0.12s ease;
  }

  .card-item:hover {
    border-color: var(--aura-border);
  }

  .card-top {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .card-name-group {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
  }

  .card-title {
    font-size: 0.88rem;
    font-weight: 600;
    color: var(--aura-text);
  }

  .tag {
    font-size: 0.68rem;
    font-family: var(--aura-font-mono);
    padding: 0.1rem 0.35rem;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border-subtle);
    border-radius: 3px;
    color: var(--aura-text-faint);
  }

  .author {
    font-size: 0.72rem;
    color: var(--aura-text-faint);
  }

  .card-desc {
    font-size: 0.78rem;
    line-height: 1.45;
    color: var(--aura-text-muted);
    margin: 0;
  }

  .card-actions {
    display: flex;
    justify-content: flex-end;
  }

  .installed-tag {
    font-size: 0.72rem;
    font-weight: 500;
    color: var(--aura-accent);
    padding: 0.2rem 0.5rem;
  }

  /* Installed List */
  .installed-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .installed-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.65rem 0.85rem;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border-subtle);
    border-radius: 6px;
  }

  .installed-info {
    display: flex;
    align-items: center;
    gap: 0.65rem;
  }

  .theme-name {
    font-size: 0.86rem;
    font-weight: 600;
    color: var(--aura-text);
  }

  .mode-badge {
    font-size: 0.7rem;
    padding: 0.1rem 0.4rem;
    background: var(--aura-bg);
    border-radius: 3px;
    color: var(--aura-text-faint);
  }

  .theme-author,
  .theme-desc {
    font-size: 0.76rem;
    color: var(--aura-text-muted);
  }

  .row-actions {
    display: flex;
    align-items: center;
    gap: 0.45rem;
  }

  /* Actions & Buttons */
  .action-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.3rem 0.65rem;
    font-size: 0.76rem;
    font-weight: 500;
    border-radius: 4px;
    cursor: pointer;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    transition: all 0.12s ease;
  }

  .action-btn:hover {
    background: var(--aura-surface-hover);
    border-color: var(--aura-accent);
  }

  .action-btn.primary {
    background: var(--aura-accent);
    border-color: var(--aura-accent);
    color: var(--aura-accent-fg);
  }

  .action-btn.primary:hover {
    opacity: 0.9;
  }

  .action-btn.danger {
    color: #f38ba8;
    border-color: rgba(243, 139, 168, 0.3);
  }

  .action-btn.danger:hover {
    background: rgba(243, 139, 168, 0.1);
    border-color: #f38ba8;
  }

  .action-btn.active-toggle {
    background: var(--aura-accent);
    color: var(--aura-accent-fg);
    border-color: var(--aura-accent);
  }

  /* Form Elements */
  .form-grid {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border-subtle);
    border-radius: 6px;
    padding: 1rem;
  }

  .form-row {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .form-label {
    font-size: 0.78rem;
    font-weight: 600;
    color: var(--aura-text);
  }

  .form-input,
  .form-textarea {
    width: 100%;
    box-sizing: border-box;
    padding: 0.5rem 0.65rem;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    border-radius: 4px;
    font-size: 0.84rem;
    color: var(--aura-text);
    outline: none;
    transition: border-color 0.12s ease;
  }

  .form-input:focus,
  .form-textarea:focus {
    border-color: var(--aura-accent);
  }

  .code-font {
    font-family: var(--aura-font-mono);
    line-height: 1.45;
    font-size: 0.8rem;
  }

  .aura-checkbox-container {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    font-size: 0.8rem;
    color: var(--aura-text-muted);
    cursor: pointer;
    user-select: none;
  }

  .aura-task-btn {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    border: 1.5px solid var(--aura-border);
    background: var(--aura-bg);
    color: var(--aura-accent-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    margin: 0;
    flex-shrink: 0;
    transition: all 0.12s ease;
  }

  .aura-task-btn.is-checked {
    background: var(--aura-accent);
    border-color: var(--aura-accent);
    color: var(--aura-accent-fg);
  }

  .form-actions {
    display: flex;
    justify-content: flex-end;
    margin-top: 0.5rem;
  }

  .empty-hint {
    padding: 1.5rem;
    text-align: center;
    font-size: 0.82rem;
    color: var(--aura-text-faint);
    background: var(--aura-surface);
    border: 1px dashed var(--aura-border-subtle);
    border-radius: 6px;
  }
</style>
