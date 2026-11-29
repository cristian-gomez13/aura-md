import { invoke } from '@tauri-apps/api/core';

export interface FileEntry {
  name: string;
  path: string;
  is_dir: boolean;
  size?: number | null;
  extension?: string | null;
  modified?: number | null;
}

export type ExportFormat =
  | 'pdf'
  | 'html'
  | 'standalone_html'
  | 'docx'
  | 'epub'
  | 'slides'
  | 'presentation';

export interface ExportOptions {
  content: string;
  format: ExportFormat;
  themeCss?: string;
  title?: string;
  outputPath?: string | null;
}

// ==================== Plugins & Themes Interfaces ====================

export interface PluginManifest {
  id: string;
  name: string;
  version: string;
  description: string;
  author: string;
  enabled: boolean;
  entry_script?: string | null;
  settings_schema?: string | null;
  created_at?: number | null;
}

export interface CustomTheme {
  id: string;
  name: string;
  description?: string | null;
  is_dark: boolean;
  css_variables: string;
  author?: string | null;
  created_at?: number | null;
}

export interface TemplateItem {
  id: string;
  name: string;
  description: string;
  author: string;
  category: string;
  version: string;
  icon?: string | null;
  preview_css?: string | null;
  default_config?: string | null;
}

export interface TemplateCatalog {
  plugins: TemplateItem[];
  themes: TemplateItem[];
}

export interface SessionTab {
  id: string;
  path: string | null;
  title: string;
  content?: string;
  isDirty: boolean;
  cursorPosition?: number;
}

export interface SessionState {
  activeTabIndex: number;
  tabs: SessionTab[];
  activeWorkspacePath?: string | null;
}

// ==================== File System & Export IPC ====================

/**
 * Reads a text file from disk.
 */
export async function readFile(path: string): Promise<string> {
  return await invoke<string>('read_file', { path });
}

/**
 * Atomically writes content to a file to prevent corruption.
 */
export async function writeFileAtomic(path: string, content: string): Promise<void> {
  return await invoke<void>('write_file_atomic', { path, content });
}

/**
 * Lists entries in a directory, sorted with directories first.
 */
export async function listDirectory(path: string): Promise<FileEntry[]> {
  return await invoke<FileEntry[]>('list_directory', { path });
}

/**
 * Opens a native OS file or directory picker.
 * @param kind 'file' | 'save' | 'directory'
 */
export async function browseDialog(
  kind: 'file' | 'save' | 'directory' | 'save_file' | 'folder' = 'file'
): Promise<string | null> {
  return await invoke<string | null>('browse_dialog', { kind });
}

/**
 * Universal Themed Document Exporter.
 * Supports: PDF, Standalone HTML, Word DOCX, EPUB 3, and Slide presentations.
 */
export async function exportDocument(options: ExportOptions): Promise<string> {
  return await invoke<string>('export_document', {
    content: options.content,
    format: options.format,
    themeCss: options.themeCss || '',
    title: options.title || 'Untitled Document',
    outputPath: options.outputPath || null,
  });
}

// ==================== Plugins Management IPC ====================

/**
 * Lists all user-installed plugins from local configuration.
 */
export async function listInstalledPlugins(): Promise<PluginManifest[]> {
  return await invoke<PluginManifest[]>('list_installed_plugins');
}

/**
 * Saves or updates a plugin manifest in local configuration.
 */
export async function saveInstalledPlugin(manifest: PluginManifest): Promise<void> {
  return await invoke<void>('save_installed_plugin', { manifest });
}

/**
 * Deletes an installed plugin by its unique ID.
 */
export async function deleteInstalledPlugin(pluginId: string): Promise<void> {
  return await invoke<void>('delete_installed_plugin', { pluginId });
}

// ==================== Custom Themes Management IPC ====================

/**
 * Lists all user-installed custom themes from local configuration.
 */
export async function listInstalledThemes(): Promise<CustomTheme[]> {
  return await invoke<CustomTheme[]>('list_installed_themes');
}

/**
 * Saves or updates a custom theme with its CSS custom properties.
 */
export async function saveInstalledTheme(theme: CustomTheme): Promise<void> {
  return await invoke<void>('save_installed_theme', { theme });
}

/**
 * Deletes a custom theme by its ID.
 */
export async function deleteInstalledTheme(themeId: string): Promise<void> {
  return await invoke<void>('delete_installed_theme', { themeId });
}

// ==================== Template Catalog & Installation IPC ====================

/**
 * Fetches the curated downloadable community templates for both plugins and themes.
 */
export async function getTemplateCatalog(): Promise<TemplateCatalog> {
  return await invoke<TemplateCatalog>('get_template_catalog');
}

/**
 * Installs a community template directly into local configuration.
 * @param kind 'plugin' | 'theme'
 * @param id template identifier (e.g. 'word-count-goal', 'dracula')
 */
export async function installTemplate(
  kind: 'plugin' | 'theme' | string,
  id: string
): Promise<string> {
  return await invoke<string>('install_template', { kind, id });
}

// ==================== Multi-Tab Session Persistence IPC ====================

/**
 * Saves the active multi-tab session state (open tabs, paths, active index) to disk.
 */
export async function saveSession(tabsJson: string): Promise<void> {
  return await invoke<void>('save_session', { tabsJson });
}

/**
 * Loads the persisted multi-tab session state if present.
 */
export async function loadSession(): Promise<string | null> {
  return await invoke<string | null>('load_session');
}
