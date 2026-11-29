<script lang="ts">
  import { onMount } from 'svelte';
import { check } from '@tauri-apps/plugin-updater';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import Icons from './lib/Icons.svelte';
  import Sidebar from './lib/Sidebar.svelte';
  import StatusBar from './lib/StatusBar.svelte';
  import Editor from './lib/Editor.svelte';
  import TabBar from './lib/TabBar.svelte';
  import CommandPalette from './lib/CommandPalette.svelte';
  import ExportModal from './lib/ExportModal.svelte';
  import SettingsModal from './lib/SettingsModal.svelte';
  import ExtensionsModal from './lib/ExtensionsModal.svelte';
  import Toast from './lib/Toast.svelte';

  async function winMinimize() { await getCurrentWindow().minimize(); }
  async function winToggleMax() { await getCurrentWindow().toggleMaximize(); }
  async function winClose() { await getCurrentWindow().close(); }

  import type {
    ThemeId,
    EditorViewMode,
    CommandItem,
    ToastMessage,
    UserSettings,
    EditorTab,
  } from './lib/types';
  import { THEMES, THEME_LIST, applyTheme, generateThemeCss } from './lib/themes';
  import { calculateStats } from './lib/markdown';
  import {
    readFile,
    writeFileAtomic,
    listDirectory,
    browseDialog,
    exportDocument,
    saveSession,
    loadSession,
    type FileEntry,
    type ExportFormat,
  } from './lib/ipc';

  const DEFAULT_CONTENT = `# Welcome to Aura MD

A modern, distraction-free markdown workspace with live formatting, split-view selection synchronizer, fluid command palette navigation, and universal themed export.

---

### Core Highlights
- **Live View**: Clean, distraction-free read-only rendering of your document.
- **Split View with Live Selection Sync**: Click or select any block in the live preview to instantly select and highlight the raw markdown.
- **Universal Command Palette**: Press \`Ctrl + P\` or \`F1\` to search every action, theme, and exporter.
- **Inline Block Menu**: Type \`/\` in Split or Raw mode to insert headings, checklists, callouts, and tables.
- **Curated Theme Engine**: 5 meticulously crafted themes that carry directly into your exported documents.

### Interactive Checklist
- [x] Tauri v2 Rust native architecture
- [x] Zero-slop minimalist UI & typography
- [ ] Write my next masterpiece

> [!NOTE] Design Principle
> Restraint is what makes an interface timeless. Aura MD uses purposeful whitespace, high-contrast typography, and zero decorative fluff.

\`\`\`rust
fn main() {
    println!("Aura MD: The crème de la crème of markdown editors.");
}
\`\`\`

| Feature | Aura MD | Generic Editors |
| --- | --- | --- |
| Live Preview | Instant | Delayed preview |
| Theme-Preserving Exports | Native Rust | Raw styling |
| Distraction-Free Zen | Golden-ratio | Cluttered chrome |
`;

  // Multi-Tab State
  let tabs = $state<EditorTab[]>([
    {
      id: 'tab-initial',
      path: null,
      title: 'Welcome to Aura MD',
      content: DEFAULT_CONTENT,
      isDirty: false,
    },
  ]);
  let activeTabId = $state<string>('tab-initial');

  // Active Tab Derived Properties
  let activeTab = $derived(tabs.find((t) => t.id === activeTabId) || tabs[0]);
  let currentFilePath = $derived(activeTab?.path || '');
  let documentTitle = $derived(activeTab?.title || 'Untitled Document');
  let editorContent = $derived(activeTab?.content || '');
  let isDirty = $derived(activeTab?.isDirty || false);

  // General App State
  let activeThemeId = $state<ThemeId>('obsidian');
  let viewMode = $state<EditorViewMode>('live');
  let zenMode = $state<boolean>(false);
  let sidebarCollapsed = $state<boolean>(false);

  // Settings State
  let settings = $state<UserSettings>({
    fontSize: '16px',
    lineHeight: '1.7',
    maxWidth: '72ch',
    fontFamily: 'sans',
    readingSpeedWpm: 200,
    showLineNumbers: true,
    defaultExportFormat: 'pdf',
  });

  // Overlays
  let commandPaletteOpen = $state<boolean>(false);
  let exportModalOpen = $state<boolean>(false);
  let settingsModalOpen = $state<boolean>(false);
  let extensionsModalOpen = $state<boolean>(false);
  let exportInitialFormat = $state<ExportFormat>('pdf');

  // Workspace / Files
  let folderPath = $state<string>('');
  let fileList = $state<FileEntry[]>([]);
  let recentFiles = $state<string[]>([]);

  // Feedback & Status
  let toast = $state<ToastMessage | null>(null);
  let statusNotification = $state<string>('Ready');

  let stats = $derived(calculateStats(editorContent));

  // Multi-Tab Session Persistence (Debounced)
  let sessionSaveTimeout: any = null;
  function persistTabsSession() {
    clearTimeout(sessionSaveTimeout);
    sessionSaveTimeout = setTimeout(async () => {
      try {
        const activeIdx = Math.max(0, tabs.findIndex((t) => t.id === activeTabId));
        const sessionPayload = {
          activeTabIndex: activeIdx,
          tabs: tabs.map((t) => ({
            id: t.id,
            path: t.path,
            title: t.title,
            content: t.content,
            isDirty: t.isDirty,
            cursorPosition: t.cursorPosition,
          })),
          activeWorkspacePath: folderPath || null,
        };
        await saveSession(JSON.stringify(sessionPayload));
      } catch (err) {
        console.warn('Session persistence error:', err);
      }
    }, 350);
  }

  onMount(async () => {
    applyTheme(activeThemeId);

    // Restore multi-tab session from disk
    try {
      const saved = await loadSession();
      if (saved) {
        const parsed = JSON.parse(saved);
        if (parsed?.tabs && Array.isArray(parsed.tabs) && parsed.tabs.length > 0) {
          tabs = parsed.tabs.map((t: any, i: number) => ({
            id: t.id || `tab-restored-${i}`,
            path: t.path || null,
            title: t.title || 'Untitled',
            content: t.content || '# Untitled\n\n',
            isDirty: !!t.isDirty,
            cursorPosition: t.cursorPosition,
          }));
          const idx =
            typeof parsed.activeTabIndex === 'number' && parsed.activeTabIndex < tabs.length
              ? parsed.activeTabIndex
              : 0;
          activeTabId = tabs[idx].id;
        }
      }
    } catch (e) {
      console.warn('Failed to restore previous session:', e);
    }

    // Check for app updates
    try {
      const update = await check();
      if (update) {
        const ok = confirm(`Update ${update.version} available. Install now?`);
        if (ok) {
          await update.downloadAndInstall();
          // relaunch
          const { relaunch } = await import('@tauri-apps/plugin-process');
          await relaunch();
        }
      }
    } catch (e) {
      console.warn('Update check failed:', e);
    }

    showToast('info', 'Aura MD ready. Press Ctrl+P for Command Palette or Ctrl+T for New Tab.');
  });

  function showToast(
    type: 'info' | 'success' | 'warning' | 'error',
    message: string,
    actionLabel?: string,
    onAction?: () => void
  ) {
    toast = {
      id: Math.random().toString(),
      type,
      message,
      actionLabel,
      onAction,
    };
    statusNotification = message;

    setTimeout(() => {
      if (toast?.message === message) {
        toast = null;
      }
    }, 4000);
  }

  // Tab Operations
  function handleSelectTab(tabId: string) {
    activeTabId = tabId;
    persistTabsSession();
  }

  function handleNewTab() {
    const newId = `tab-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    const newTab: EditorTab = {
      id: newId,
      path: null,
      title: 'Untitled Document',
      content: '# Untitled\n\n',
      isDirty: false,
    };
    tabs.push(newTab);
    activeTabId = newId;
    persistTabsSession();
    showToast('info', 'New tab opened');
  }

  function handleCloseTab(tabId: string) {
    if (tabs.length === 1) {
      // Don't close the only tab: reset it to pristine untitled
      tabs[0].path = null;
      tabs[0].title = 'Untitled Document';
      tabs[0].content = '# Untitled\n\n';
      tabs[0].isDirty = false;
      persistTabsSession();
      showToast('info', 'Reset tab');
      return;
    }

    const idx = tabs.findIndex((t) => t.id === tabId);
    if (idx !== -1) {
      tabs.splice(idx, 1);
      if (activeTabId === tabId) {
        const nextIdx = Math.max(0, idx - 1);
        activeTabId = tabs[nextIdx].id;
      }
      persistTabsSession();
    }
  }

  function cycleTab(direction: 1 | -1) {
    if (tabs.length <= 1) return;
    const currentIdx = tabs.findIndex((t) => t.id === activeTabId);
    const nextIdx = (currentIdx + direction + tabs.length) % tabs.length;
    activeTabId = tabs[nextIdx].id;
    persistTabsSession();
  }

  function switchToTabByIndex(idx: number) {
    if (idx >= 0 && idx < tabs.length) {
      activeTabId = tabs[idx].id;
      persistTabsSession();
    }
  }

  function handleContentChange(newContent: string) {
    const tab = tabs.find((t) => t.id === activeTabId);
    if (tab) {
      tab.content = newContent;
      tab.isDirty = true;
      persistTabsSession();
    }
  }

  function handleTitleChange(newTitle: string) {
    const tab = tabs.find((t) => t.id === activeTabId);
    if (tab) {
      tab.title = newTitle;
      persistTabsSession();
    }
  }

  async function handleOpenFile() {
    try {
      const picked = await browseDialog('file');
      if (picked) {
        await openFileByPath(picked);
      }
    } catch (err: any) {
      showToast('error', `Failed to open file: ${err?.message || err}`);
    }
  }

  async function openFileByPath(path: string) {
    try {
      statusNotification = `Opening ${path}...`;

      // Check if file is already open in an existing tab
      const existingTab = tabs.find((t) => t.path === path);
      if (existingTab) {
        activeTabId = existingTab.id;
        showToast('info', `Switched to "${existingTab.title}"`);
        return;
      }

      const content = await readFile(path);
      const parts = path.split(/[/\\]/);
      const fileName = parts[parts.length - 1].replace(/\.(md|markdown|txt)$/i, '');

      // If current active tab is pristine untitled, reuse it
      if (activeTab && !activeTab.path && !activeTab.isDirty && activeTab.content.trim() === '# Untitled') {
        activeTab.path = path;
        activeTab.title = fileName;
        activeTab.content = content;
        activeTab.isDirty = false;
      } else {
        const newId = `tab-${Date.now()}`;
        tabs.push({
          id: newId,
          path,
          title: fileName,
          content,
          isDirty: false,
        });
        activeTabId = newId;
      }

      if (!recentFiles.includes(path)) {
        recentFiles = [path, ...recentFiles.slice(0, 9)];
      }

      persistTabsSession();
      showToast('success', `Opened: ${fileName}`);
    } catch (err: any) {
      showToast('error', `Error reading file: ${err?.message || err}`);
    }
  }

  async function handleSaveFile() {
    try {
      let targetPath = currentFilePath;
      if (!targetPath) {
        const picked = await browseDialog('save');
        if (!picked) return;
        targetPath = picked;
      }

      await writeFileAtomic(targetPath, editorContent);
      const parts = targetPath.split(/[/\\]/);
      const fileName = parts[parts.length - 1].replace(/\.(md|markdown|txt)$/i, '');

      const tab = tabs.find((t) => t.id === activeTabId);
      if (tab) {
        tab.path = targetPath;
        tab.title = fileName;
        tab.isDirty = false;
      }

      persistTabsSession();
      showToast('success', `Saved: ${fileName}`);
    } catch (err: any) {
      showToast('error', `Save failed: ${err?.message || err}`);
    }
  }

  async function handleSaveAsFile() {
    try {
      const picked = await browseDialog('save');
      if (picked) {
        await writeFileAtomic(picked, editorContent);
        const parts = picked.split(/[/\\]/);
        const fileName = parts[parts.length - 1].replace(/\.(md|markdown|txt)$/i, '');

        const tab = tabs.find((t) => t.id === activeTabId);
        if (tab) {
          tab.path = picked;
          tab.title = fileName;
          tab.isDirty = false;
        }

        persistTabsSession();
        showToast('success', `Saved as: ${fileName}`);
      }
    } catch (err: any) {
      showToast('error', `Save failed: ${err?.message || err}`);
    }
  }

  async function handleOpenFolder() {
    try {
      const picked = await browseDialog('directory');
      if (picked) {
        folderPath = picked;
        statusNotification = `Loading directory ${picked}...`;
        fileList = await listDirectory(picked);
        showToast('info', `Loaded ${fileList.length} items from workspace`);
        persistTabsSession();
      }
    } catch (err: any) {
      showToast('error', `Directory scan failed: ${err?.message || err}`);
    }
  }

  async function handleExportDocument(
    format: ExportFormat,
    title: string,
    customPath?: string | null
  ) {
    try {
      const themeCss = generateThemeCss(activeThemeId);
      statusNotification = `Exporting to ${format.toUpperCase()} with ${THEMES[activeThemeId].name} theme...`;

      const resultPath = await exportDocument({
        content: editorContent,
        format,
        themeCss,
        title: title || documentTitle,
        outputPath: customPath || null,
      });

      showToast('success', `Exported to ${resultPath}`);
    } catch (err: any) {
      showToast('error', `Export failed: ${err?.message || err}`);
      throw err;
    }
  }

  function setTheme(id: ThemeId) {
    activeThemeId = id;
    applyTheme(id);
    showToast('info', `Theme: ${THEMES[id].name}`);
  }

  function applyCustomCssTheme(cssVarsStr: string) {
    const lines = cssVarsStr.split('\n');
    for (const line of lines) {
      const trimmed = line.trim().replace(/;$/, '');
      if (trimmed.startsWith('--')) {
        const colonIdx = trimmed.indexOf(':');
        if (colonIdx !== -1) {
          const varName = trimmed.slice(0, colonIdx).trim();
          const varValue = trimmed.slice(colonIdx + 1).trim();
          document.documentElement.style.setProperty(varName, varValue);
        }
      }
    }
  }

  function cycleTheme() {
    const list: ThemeId[] = ['obsidian', 'tokyo', 'catppuccin', 'nord', 'paper'];
    const idx = list.indexOf(activeThemeId);
    const nextTheme = list[(idx + 1) % list.length];
    setTheme(nextTheme);
  }

  function toggleZenMode() {
    zenMode = !zenMode;
    showToast('info', zenMode ? 'Zen Mode Enabled' : 'Standard Mode');
  }

  function toggleViewMode() {
    const modes: EditorViewMode[] = ['live', 'split', 'raw'];
    const idx = modes.indexOf(viewMode);
    viewMode = modes[(idx + 1) % modes.length];
    showToast(
      'info',
      `View: ${viewMode === 'live' ? 'Live View' : viewMode === 'split' ? 'Split View' : 'Raw Source'}`
    );
  }

  function handleUpdateSettings(newSettings: UserSettings) {
    settings = newSettings;
  }

  // Universal Command Palette Catalog
  const commands: CommandItem[] = [
    // Tabs actions
    {
      id: 'tab-new',
      title: 'New Tab',
      category: 'File',
      shortcut: 'Ctrl+T',
      action: handleNewTab,
    },
    {
      id: 'tab-close',
      title: 'Close Active Tab',
      category: 'File',
      shortcut: 'Ctrl+W',
      action: () => handleCloseTab(activeTabId),
    },
    {
      id: 'tab-next',
      title: 'Next Tab',
      category: 'View',
      shortcut: 'Ctrl+Tab',
      action: () => cycleTab(1),
    },
    {
      id: 'tab-prev',
      title: 'Previous Tab',
      category: 'View',
      shortcut: 'Ctrl+Shift+Tab',
      action: () => cycleTab(-1),
    },

    // Extensions & Marketplace
    {
      id: 'extensions-manage',
      title: 'Extensions: Plugins & Themes Marketplace...',
      subtitle: 'Browse and install themes, extensions, and custom CSS',
      category: 'Extensions',
      action: () => {
        extensionsModalOpen = true;
      },
    },

    // Preferences & Settings
    {
      id: 'settings-open',
      title: 'Preferences & Settings...',
      subtitle: 'Themes, typography, line height, column measure',
      category: 'Settings',
      shortcut: 'Ctrl+,',
      action: () => {
        settingsModalOpen = true;
      },
    },

    // File Actions
    {
      id: 'file-open',
      title: 'Open File...',
      category: 'File',
      shortcut: 'Ctrl+O',
      action: handleOpenFile,
    },
    {
      id: 'file-save',
      title: 'Save Document',
      category: 'File',
      shortcut: 'Ctrl+S',
      action: handleSaveFile,
    },
    {
      id: 'file-save-as',
      title: 'Save As...',
      category: 'File',
      shortcut: 'Ctrl+Shift+S',
      action: handleSaveAsFile,
    },
    {
      id: 'file-open-folder',
      title: 'Open Workspace Folder...',
      category: 'File',
      action: handleOpenFolder,
    },

    // Export Actions
    {
      id: 'export-pdf',
      title: 'Export as Styled PDF',
      subtitle: 'Native typography with active theme layout',
      category: 'Export',
      shortcut: 'Ctrl+Shift+E',
      action: () => {
        exportInitialFormat = 'pdf';
        exportModalOpen = true;
      },
    },
    {
      id: 'export-html',
      title: 'Export as Standalone HTML',
      subtitle: 'Self-contained file with inlined theme styles',
      category: 'Export',
      action: () => {
        exportInitialFormat = 'html';
        exportModalOpen = true;
      },
    },
    {
      id: 'export-docx',
      title: 'Export as Word DOCX',
      subtitle: 'Structured OpenXML document with formatted headings',
      category: 'Export',
      action: () => {
        exportInitialFormat = 'docx';
        exportModalOpen = true;
      },
    },
    {
      id: 'export-epub',
      title: 'Export as eBook EPUB 3',
      subtitle: 'Reflowable eBook package with navigation map',
      category: 'Export',
      action: () => {
        exportInitialFormat = 'epub';
        exportModalOpen = true;
      },
    },
    {
      id: 'export-slides',
      title: 'Export as Presentation Slides',
      subtitle: 'Interactive presentation deck with slide navigation',
      category: 'Export',
      action: () => {
        exportInitialFormat = 'slides';
        exportModalOpen = true;
      },
    },

    // View Actions
    {
      id: 'view-live',
      title: 'View: Live Preview (Read Only)',
      category: 'View',
      action: () => {
        viewMode = 'live';
      },
    },
    {
      id: 'view-split',
      title: 'View: Split Editor & Preview (Selection Synced)',
      category: 'View',
      action: () => {
        viewMode = 'split';
      },
    },
    {
      id: 'view-raw',
      title: 'View: Raw Source Buffer',
      category: 'View',
      action: () => {
        viewMode = 'raw';
      },
    },
    {
      id: 'view-zen',
      title: 'Toggle Zen Mode (Distraction-Free)',
      category: 'View',
      shortcut: 'F11',
      action: toggleZenMode,
    },
    {
      id: 'view-sidebar',
      title: 'Toggle Sidebar',
      category: 'View',
      shortcut: 'Ctrl+B',
      action: () => {
        sidebarCollapsed = !sidebarCollapsed;
      },
    },

    // Themes
    {
      id: 'theme-obsidian',
      title: 'Theme: Obsidian Noir',
      subtitle: 'Deep true black with silver typography',
      category: 'Theme',
      action: () => setTheme('obsidian'),
    },
    {
      id: 'theme-tokyo',
      title: 'Theme: Tokyo Night',
      subtitle: 'Refined deep indigo night palette',
      category: 'Theme',
      action: () => setTheme('tokyo'),
    },
    {
      id: 'theme-catppuccin',
      title: 'Theme: Catppuccin Mocha',
      subtitle: 'Warm pastel dark theme with lavender accents',
      category: 'Theme',
      action: () => setTheme('catppuccin'),
    },
    {
      id: 'theme-nord',
      title: 'Theme: Nord',
      subtitle: 'Arctic, clean slate blue with frost highlights',
      category: 'Theme',
      action: () => setTheme('nord'),
    },
    {
      id: 'theme-paper',
      title: 'Theme: Editorial Paper',
      subtitle: 'Warm ivory light aesthetic with classical serif typography',
      category: 'Theme',
      action: () => setTheme('paper'),
    },

    // Insert actions
    {
      id: 'insert-table',
      title: 'Insert Table',
      category: 'Insert',
      action: () => {
        handleContentChange(
          editorContent + '\n\n| Column 1 | Column 2 |\n| --- | --- |\n| Item 1 | Item 2 |\n'
        );
      },
    },
    {
      id: 'insert-callout',
      title: 'Insert Callout Note',
      category: 'Insert',
      action: () => {
        handleContentChange(editorContent + '\n\n> [!NOTE]\n> Enter callout content here.\n');
      },
    },
  ];

  // Global Keyboard Shortcuts
  function handleGlobalKeyDown(e: KeyboardEvent) {
    // Ctrl + Tab / Ctrl + Shift + Tab: Switch tabs
    if ((e.ctrlKey || e.metaKey) && e.key === 'Tab') {
      e.preventDefault();
      cycleTab(e.shiftKey ? -1 : 1);
      return;
    }

    // Ctrl + 1..9: Jump to tab
    if ((e.ctrlKey || e.metaKey) && /^[1-9]$/.test(e.key)) {
      e.preventDefault();
      switchToTabByIndex(parseInt(e.key, 10) - 1);
      return;
    }

    // Ctrl + W: Close Active Tab
    if ((e.ctrlKey || e.metaKey) && (e.key === 'w' || e.key === 'W')) {
      e.preventDefault();
      handleCloseTab(activeTabId);
      return;
    }

    // Ctrl + T or Ctrl + N: New Tab
    if ((e.ctrlKey || e.metaKey) && (e.key === 't' || e.key === 'T' || e.key === 'n' || e.key === 'N')) {
      e.preventDefault();
      handleNewTab();
      return;
    }

    // Ctrl + ,: Open Settings
    if ((e.ctrlKey || e.metaKey) && e.key === ',') {
      e.preventDefault();
      settingsModalOpen = !settingsModalOpen;
      return;
    }

    // Ctrl + P or F1: Command Palette
    if (((e.ctrlKey || e.metaKey) && (e.key === 'p' || e.key === 'P')) || e.key === 'F1') {
      e.preventDefault();
      commandPaletteOpen = !commandPaletteOpen;
      return;
    }

    // Ctrl + S: Save
    if ((e.ctrlKey || e.metaKey) && (e.key === 's' || e.key === 'S')) {
      e.preventDefault();
      if (e.shiftKey) {
        handleSaveAsFile();
      } else {
        handleSaveFile();
      }
      return;
    }

    // Ctrl + O: Open
    if ((e.ctrlKey || e.metaKey) && (e.key === 'o' || e.key === 'O')) {
      e.preventDefault();
      handleOpenFile();
      return;
    }

    // Ctrl + B: Sidebar toggle
    if ((e.ctrlKey || e.metaKey) && (e.key === 'b' || e.key === 'B')) {
      e.preventDefault();
      sidebarCollapsed = !sidebarCollapsed;
      return;
    }

    // F11 or Ctrl + Shift + Z: Zen Mode
    if (
      e.key === 'F11' ||
      ((e.ctrlKey || e.metaKey) && e.shiftKey && (e.key === 'z' || e.key === 'Z'))
    ) {
      e.preventDefault();
      toggleZenMode();
      return;
    }

    // Ctrl + /: Toggle view mode
    if ((e.ctrlKey || e.metaKey) && e.key === '/') {
      e.preventDefault();
      toggleViewMode();
      return;
    }

    // Ctrl + Shift + E: Export
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && (e.key === 'e' || e.key === 'E')) {
      e.preventDefault();
      exportModalOpen = true;
      return;
    }
  }
</script>

<svelte:window onkeydown={handleGlobalKeyDown} />

<div class="aura-app" class:is-zen={zenMode}>
  {#if !zenMode}
    <div class="aura-titlebar" data-tauri-drag-region>
      <div class="titlebar-controls">
        <button type="button" class="win-btn" onclick={winMinimize} aria-label="Minimize">─</button>
        <button type="button" class="win-btn" onclick={winToggleMax} aria-label="Maximize">□</button>
        <button type="button" class="win-btn win-close" onclick={winClose} aria-label="Close">×</button>
      </div>
    </div>
    <header class="aura-header">
      <div class="brand">
        <svg class="logo-mark" viewBox="0 0 64 64" width="24" height="24" aria-hidden="true">
          <defs>
            <linearGradient id="lg" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#7c3aed"/>
              <stop offset="100%" stop-color="#06b6d4"/>
            </linearGradient>
          </defs>
          <rect x="4" y="4" width="56" height="56" rx="14" fill="url(#lg)"/>
          <path d="M20 46 L32 18 L44 46" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
          <line x1="25" y1="34" x2="39" y2="34" stroke="#fff" stroke-width="4" stroke-linecap="round"/>
        </svg>
        <span class="app-title">Aura MD</span>
      </div>

      <div class="doc-header-center">
        <input
          type="text"
          value={documentTitle}
          oninput={(e) => handleTitleChange((e.target as HTMLInputElement).value)}
          class="title-input"
          placeholder="Document Title"
        />
        {#if currentFilePath}
          <span class="path-badge" title={currentFilePath}>{currentFilePath}</span>
        {/if}
      </div>

      <div class="header-actions">
        <!-- View Mode Segmented Control -->
        <div class="segmented-control" role="group" aria-label="Editor View Modes">
          <button
            type="button"
            class="seg-btn"
            class:is-active={viewMode === 'live'}
            onclick={() => (viewMode = 'live')}
            title="Live Preview (Read Only)"
          >
            Live
          </button>
          <button
            type="button"
            class="seg-btn"
            class:is-active={viewMode === 'split'}
            onclick={() => (viewMode = 'split')}
            title="Split Editor & Preview (Selection Synced)"
          >
            Split
          </button>
          <button
            type="button"
            class="seg-btn"
            class:is-active={viewMode === 'raw'}
            onclick={() => (viewMode = 'raw')}
            title="Raw Markdown Buffer"
          >
            Raw
          </button>
        </div>

        <button
          type="button"
          class="btn-icon"
          onclick={handleSaveFile}
          title="Save Document (Ctrl+S)"
        >
          <Icons name="save" size={15} />
        </button>

        <button
          type="button"
          class="btn-icon"
          onclick={() => (exportModalOpen = true)}
          title="Export Document (Ctrl+Shift+E)"
        >
          <Icons name="export" size={15} />
        </button>

        <button
          type="button"
          class="btn-icon"
          onclick={() => (extensionsModalOpen = true)}
          title="Plugins & Themes Marketplace"
        >
          <Icons name="puzzle" size={15} />
        </button>

        <button
          type="button"
          class="btn-icon"
          onclick={toggleZenMode}
          title="Zen Mode (F11)"
        >
          <Icons name="zen" size={15} />
        </button>

        <!-- Prominent Settings Button -->
        <button
          type="button"
          class="settings-top-btn"
          onclick={() => (settingsModalOpen = true)}
          title="Preferences & Settings (Ctrl+,)"
        >
          <Icons name="settings" size={14} />
          <span>Settings</span>
        </button>

        <button
          type="button"
          class="palette-trigger-btn"
          onclick={() => (commandPaletteOpen = true)}
          title="Universal Command Palette (Ctrl+P / F1)"
        >
          <Icons name="search" size={13} />
          <kbd>Ctrl P</kbd>
        </button>
      </div>
    </header>
  {/if}

  <main class="aura-workspace">
    {#if !zenMode}
      <Sidebar
        collapsed={sidebarCollapsed}
        {currentFilePath}
        {folderPath}
        {fileList}
        {recentFiles}
        onSelectFile={openFileByPath}
        onNewFile={handleNewTab}
        onOpenFile={handleOpenFile}
        onOpenFolder={handleOpenFolder}
        onToggleCollapse={() => (sidebarCollapsed = !sidebarCollapsed)}
        onOpenSettings={() => (settingsModalOpen = true)}
      />
    {/if}

    <div class="workspace-editor-column">
      {#if !zenMode}
        <TabBar
          {tabs}
          {activeTabId}
          onSelectTab={handleSelectTab}
          onCloseTab={handleCloseTab}
          onNewTab={handleNewTab}
        />
      {/if}

      <Editor
        content={editorContent}
        {viewMode}
        {zenMode}
        {settings}
        onChange={handleContentChange}
      />
    </div>
  </main>

  {#if !zenMode}
    <StatusBar
      {stats}
      {currentFilePath}
      {isDirty}
      {activeThemeId}
      {viewMode}
      {statusNotification}
      onToggleViewMode={toggleViewMode}
      onCycleTheme={cycleTheme}
      onOpenCommandPalette={() => (commandPaletteOpen = true)}
      onOpenExportModal={() => (exportModalOpen = true)}
      onOpenSettings={() => (settingsModalOpen = true)}
    />
  {/if}

  <!-- Overlays -->
  <CommandPalette
    open={commandPaletteOpen}
    {commands}
    onClose={() => (commandPaletteOpen = false)}
  />

  <ExportModal
    open={exportModalOpen}
    initialFormat={exportInitialFormat}
    {documentTitle}
    onClose={() => (exportModalOpen = false)}
    onExport={handleExportDocument}
  />

  <SettingsModal
    open={settingsModalOpen}
    {activeThemeId}
    {settings}
    onClose={() => (settingsModalOpen = false)}
    onSelectTheme={setTheme}
    onUpdateSettings={handleUpdateSettings}
    onOpenExtensions={() => (extensionsModalOpen = true)}
  />

  <ExtensionsModal
    open={extensionsModalOpen}
    onClose={() => (extensionsModalOpen = false)}
    onApplyCustomTheme={(cssVars, name) => {
      applyCustomCssTheme(cssVars);
      showToast('success', `Applied custom theme "${name}"`);
    }}
    onToast={(msg, type) => showToast(type || 'info', msg)}
  />

  <Toast {toast} onDismiss={() => (toast = null)} />
</div>

<style>
  .aura-app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    background: var(--aura-bg);
    color: var(--aura-text);
    overflow: hidden;
  }

  .aura-titlebar {
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    background: var(--aura-bg, #1e1e2e);
    -webkit-app-region: drag;
    padding-right: 8px;
  }
  .titlebar-controls { display: flex; -webkit-app-region: no-drag; align-items: stretch; height: 100%; }
  .win-btn {
    width: 46px; height: 28px; border: none; border-radius: 0;
    background: transparent; cursor: pointer; padding: 0; font-size: 12px;
    color: var(--aura-fg, #cdd6f4); transition: background 0.15s;
    display: flex; align-items: center; justify-content: center;
  }
  .win-btn:hover { background: rgba(255,255,255,0.08); }
  .win-close:hover { background: #e81123; color: #fff; }
  .aura-header {
    height: 42px;
    background: var(--aura-surface);
    border-bottom: 1px solid var(--aura-border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 1rem;
    gap: 1rem;
    flex-shrink: 0;
    user-select: none;
    z-index: 40;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 0.55rem;
  }

  .logo-mark {
    background: var(--aura-accent);
    color: var(--aura-accent-fg);
    font-weight: 800;
    font-size: 0.78rem;
    width: 20px;
    height: 20px;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
    line-height: 1;
  }

  .app-title {
    font-weight: 700;
    font-size: 0.95rem;
    letter-spacing: -0.02em;
    color: var(--aura-text);
  }

  .doc-header-center {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.65rem;
    max-width: 520px;
  }

  .title-input {
    background: var(--aura-bg);
    border: 1px solid var(--aura-border-subtle);
    color: var(--aura-text);
    font-size: 0.84rem;
    font-weight: 500;
    padding: 0.25rem 0.6rem;
    border-radius: 4px;
    width: 220px;
    outline: none;
    transition: all 0.1s ease;
  }

  .title-input:focus {
    border-color: var(--aura-accent);
    width: 280px;
  }

  .path-badge {
    font-size: 0.7rem;
    color: var(--aura-text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 240px;
    font-family: var(--aura-font-mono);
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 0.45rem;
  }

  .segmented-control {
    display: flex;
    background: var(--aura-bg);
    border: 1px solid var(--aura-border);
    border-radius: 4px;
    padding: 2px;
  }

  .seg-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-muted);
    font-size: 0.72rem;
    font-weight: 500;
    padding: 0.15rem 0.55rem;
    border-radius: 3px;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .seg-btn:hover {
    color: var(--aura-text);
  }

  .seg-btn.is-active {
    background: var(--aura-surface-active);
    color: var(--aura-text);
    font-weight: 600;
  }

  .btn-icon {
    background: transparent;
    border: 1px solid transparent;
    color: var(--aura-text-muted);
    padding: 0.35rem;
    border-radius: 4px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.1s ease;
  }

  .btn-icon:hover {
    background: var(--aura-surface-hover);
    color: var(--aura-text);
    border-color: var(--aura-border-subtle);
  }

  .settings-top-btn {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    background: var(--aura-surface-hover);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.25rem 0.6rem;
    border-radius: 4px;
    font-size: 0.76rem;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.1s ease;
  }

  .settings-top-btn:hover {
    background: var(--aura-surface-active);
  }

  .palette-trigger-btn {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    background: var(--aura-surface-hover);
    border: 1px solid var(--aura-border);
    color: var(--aura-text);
    padding: 0.25rem 0.55rem;
    border-radius: 4px;
    font-size: 0.76rem;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.1s ease;
  }

  .palette-trigger-btn:hover {
    background: var(--aura-surface-active);
  }

  .palette-trigger-btn kbd {
    background: var(--aura-kbd-bg);
    border: 1px solid var(--aura-border-subtle);
    color: var(--aura-text-muted);
    font-size: 0.65rem;
    padding: 0.1rem 0.3rem;
    border-radius: 3px;
    font-family: var(--aura-font-mono);
  }

  .aura-workspace {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .workspace-editor-column {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
  }

  .aura-app.is-zen {
    background: var(--aura-bg);
  }
</style>
