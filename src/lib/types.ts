export type ThemeId = 'obsidian' | 'tokyo' | 'catppuccin' | 'nord' | 'paper';

export interface ThemeDefinition {
  id: ThemeId;
  name: string;
  description: string;
  mode: 'dark' | 'light';
  fontFamily: 'sans' | 'serif';
  cssVars: Record<string, string>;
}

export type EditorViewMode = 'live' | 'split' | 'raw';

export interface CommandItem {
  id: string;
  title: string;
  subtitle?: string;
  category: 'File' | 'Export' | 'View' | 'Theme' | 'Insert' | 'Settings' | 'Extensions';
  shortcut?: string;
  action: () => void | Promise<void>;
}

export interface SlashMenuItem {
  id: string;
  label: string;
  description: string;
  snippet: string;
  cursorOffset?: number;
}

export interface DocumentStats {
  words: number;
  characters: number;
  readingTimeMinutes: number;
  lines: number;
}

export interface ToastMessage {
  id: string;
  type: 'info' | 'success' | 'warning' | 'error';
  message: string;
  actionLabel?: string;
  onAction?: () => void;
}

export interface UserSettings {
  fontSize: '14px' | '16px' | '18px';
  lineHeight: '1.5' | '1.7' | '1.9';
  maxWidth: '65ch' | '72ch' | '100%';
  fontFamily: 'sans' | 'serif' | 'mono';
  readingSpeedWpm: number;
  showLineNumbers: boolean;
  defaultExportFormat: 'pdf' | 'html' | 'docx' | 'epub' | 'slides';
}

export interface EditorTab {
  id: string;
  path: string | null;
  title: string;
  content: string;
  isDirty: boolean;
  cursorPosition?: number;
}
