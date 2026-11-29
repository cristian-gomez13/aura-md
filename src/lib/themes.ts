import type { ThemeId, ThemeDefinition } from './types';

export const THEMES: Record<ThemeId, ThemeDefinition> = {
  obsidian: {
    id: 'obsidian',
    name: 'Obsidian Noir',
    description: 'Deep true black with high-contrast silver typography',
    mode: 'dark',
    fontFamily: 'sans',
    cssVars: {
      '--aura-bg': '#09090b',
      '--aura-surface': '#121215',
      '--aura-surface-hover': '#1c1c21',
      '--aura-surface-active': '#26262d',
      '--aura-border': '#27272a',
      '--aura-border-subtle': '#1e1e24',
      '--aura-text': '#fafafa',
      '--aura-text-muted': '#a1a1aa',
      '--aura-text-faint': '#71717a',
      '--aura-accent': '#e4e4e7',
      '--aura-accent-fg': '#09090b',
      '--aura-code-bg': '#141418',
      '--aura-code-border': '#27272a',
      '--aura-quote-bg': '#121216',
      '--aura-quote-bar': '#52525b',
      '--aura-table-stripe': '#101014',
      '--aura-kbd-bg': '#1e1e24',
      '--aura-font-body': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif',
      '--aura-font-heading': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif',
      '--aura-font-mono': '"JetBrains Mono", Consolas, "Fira Code", monospace',
    },
  },
  tokyo: {
    id: 'tokyo',
    name: 'Tokyo Night',
    description: 'Refined deep indigo night with calm sapphire accents',
    mode: 'dark',
    fontFamily: 'sans',
    cssVars: {
      '--aura-bg': '#1a1b26',
      '--aura-surface': '#16161e',
      '--aura-surface-hover': '#202231',
      '--aura-surface-active': '#292e42',
      '--aura-border': '#292e42',
      '--aura-border-subtle': '#1f2335',
      '--aura-text': '#c0caf5',
      '--aura-text-muted': '#7aa2f7',
      '--aura-text-faint': '#565f89',
      '--aura-accent': '#7aa2f7',
      '--aura-accent-fg': '#15161e',
      '--aura-code-bg': '#16161e',
      '--aura-code-border': '#292e42',
      '--aura-quote-bg': '#1b1d2b',
      '--aura-quote-bar': '#3d59a1',
      '--aura-table-stripe': '#181924',
      '--aura-kbd-bg': '#24283b',
      '--aura-font-body': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      '--aura-font-heading': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      '--aura-font-mono': '"JetBrains Mono", Consolas, monospace',
    },
  },
  catppuccin: {
    id: 'catppuccin',
    name: 'Catppuccin Mocha',
    description: 'Warm pastel dark theme with gentle lavender tones',
    mode: 'dark',
    fontFamily: 'sans',
    cssVars: {
      '--aura-bg': '#1e1e2e',
      '--aura-surface': '#181825',
      '--aura-surface-hover': '#24253a',
      '--aura-surface-active': '#313244',
      '--aura-border': '#313244',
      '--aura-border-subtle': '#25263a',
      '--aura-text': '#cdd6f4',
      '--aura-text-muted': '#a6adc8',
      '--aura-text-faint': '#6c7086',
      '--aura-accent': '#89b4fa',
      '--aura-accent-fg': '#11111b',
      '--aura-code-bg': '#181825',
      '--aura-code-border': '#313244',
      '--aura-quote-bg': '#1c1c2c',
      '--aura-quote-bar': '#89b4fa',
      '--aura-table-stripe': '#1a1a29',
      '--aura-kbd-bg': '#313244',
      '--aura-font-body': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      '--aura-font-heading': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      '--aura-font-mono': '"JetBrains Mono", Consolas, monospace',
    },
  },
  nord: {
    id: 'nord',
    name: 'Nord',
    description: 'Arctic, clean slate blue with frost highlights',
    mode: 'dark',
    fontFamily: 'sans',
    cssVars: {
      '--aura-bg': '#2e3440',
      '--aura-surface': '#242933',
      '--aura-surface-hover': '#323946',
      '--aura-surface-active': '#3b4252',
      '--aura-border': '#3b4252',
      '--aura-border-subtle': '#2d333f',
      '--aura-text': '#eceff4',
      '--aura-text-muted': '#d8dee9',
      '--aura-text-faint': '#7b88a1',
      '--aura-accent': '#88c0d0',
      '--aura-accent-fg': '#2e3440',
      '--aura-code-bg': '#242933',
      '--aura-code-border': '#3b4252',
      '--aura-quote-bg': '#292e39',
      '--aura-quote-bar': '#81a1c1',
      '--aura-table-stripe': '#282d38',
      '--aura-kbd-bg': '#3b4252',
      '--aura-font-body': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      '--aura-font-heading': '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      '--aura-font-mono': '"JetBrains Mono", Consolas, monospace',
    },
  },
  paper: {
    id: 'paper',
    name: 'Editorial Paper',
    description: 'Warm ivory light aesthetic with classical serif typography',
    mode: 'light',
    fontFamily: 'serif',
    cssVars: {
      '--aura-bg': '#faf8f5',
      '--aura-surface': '#f3efe6',
      '--aura-surface-hover': '#ebe5d8',
      '--aura-surface-active': '#e2dbcc',
      '--aura-border': '#e4decb',
      '--aura-border-subtle': '#ece7da',
      '--aura-text': '#2c2825',
      '--aura-text-muted': '#5c554e',
      '--aura-text-faint': '#8a8278',
      '--aura-accent': '#8c4b27',
      '--aura-accent-fg': '#faf8f5',
      '--aura-code-bg': '#f0ebe0',
      '--aura-code-border': '#ded7c5',
      '--aura-quote-bg': '#f5f0e6',
      '--aura-quote-bar': '#8c4b27',
      '--aura-table-stripe': '#f4efe5',
      '--aura-kbd-bg': '#e8e2d4',
      '--aura-font-body': '"Newsreader", "Charter", "Georgia", "Cambria", serif',
      '--aura-font-heading': '"Newsreader", "Charter", "Georgia", serif',
      '--aura-font-mono': '"JetBrains Mono", Consolas, monospace',
    },
  },
};

export const THEME_LIST = Object.values(THEMES);

/**
 * Generates valid CSS declarations string for Tauri exportDocument IPC.
 * This guarantees exported documents honor the chosen aesthetic!
 */
export function generateThemeCss(themeId: ThemeId): string {
  const theme = THEMES[themeId] || THEMES.obsidian;
  const entries = Object.entries(theme.cssVars)
    .map(([key, value]) => `  ${key}: ${value};`)
    .join('\n');

  return `:root {\n${entries}\n  color-scheme: ${theme.mode};\n}`;
}

/**
 * Applies the selected theme variables directly to document.documentElement.
 */
export function applyTheme(themeId: ThemeId): void {
  const theme = THEMES[themeId] || THEMES.obsidian;
  const root = document.documentElement;

  for (const [key, value] of Object.entries(theme.cssVars)) {
    root.style.setProperty(key, value);
  }

  root.setAttribute('data-theme', theme.id);
  root.setAttribute('data-theme-mode', theme.mode);
}
