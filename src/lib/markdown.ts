import type { DocumentStats } from './types';

export interface MarkdownBlock {
  id: string;
  type:
    | 'heading'
    | 'paragraph'
    | 'quote'
    | 'callout'
    | 'code'
    | 'task'
    | 'bullet'
    | 'numbered'
    | 'table'
    | 'divider'
    | 'empty';
  raw: string;
  lineStart: number;
  lineEnd: number;
  level?: number;
  calloutType?: 'note' | 'tip' | 'important' | 'warning' | 'caution';
  calloutTitle?: string;
  language?: string;
  code?: string;
  taskChecked?: boolean;
  tableHeaders?: string[];
  tableRows?: string[][];
}

/**
 * Calculates real document metrics without slop or invented numbers.
 */
export function calculateStats(markdown: string): DocumentStats {
  const characters = markdown.length;
  const lines = markdown.split('\n').length;
  // Clean markdown syntax for realistic word count
  const cleanText = markdown
    .replace(/```[\s\S]*?```/g, ' ')
    .replace(/`.*?`/g, ' ')
    .replace(/[#*~_>|[\]()-]/g, ' ')
    .trim();

  const words = cleanText.length > 0 ? cleanText.split(/\s+/).filter(Boolean).length : 0;
  const readingTimeMinutes = Math.max(1, Math.ceil(words / 200));

  return { words, characters, readingTimeMinutes, lines };
}

/**
 * Escapes raw HTML to prevent injection while allowing parsed markdown.
 */
export function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#039;');
}

/**
 * Renders inline markdown tokens (bold, italic, code, strike, link) into styled HTML spans,
 * completely stripping raw markdown annotations (*, **, _, ~, `) so the preview is clean.
 */
export function renderInlineMarkdown(text: string): string {
  let escaped = escapeHtml(text);

  // Inline code: `code`
  escaped = escaped.replace(/`([^`]+)`/g, '<code class="aura-inline-code">$1</code>');

  // Bold + Italic: ***text*** or ___text___
  escaped = escaped.replace(/\*\*\*([^*]+)\*\*\*/g, '<strong><em>$1</em></strong>');
  escaped = escaped.replace(/___([^_]+)___/g, '<strong><em>$1</em></strong>');

  // Bold: **text** or __text__
  escaped = escaped.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  escaped = escaped.replace(/__([^_]+)__/g, '<strong>$1</strong>');

  // Italic: *text* or _text_
  escaped = escaped.replace(/\*([^*]+)\*/g, '<em>$1</em>');
  escaped = escaped.replace(/_([^_]+)_/g, '<em>$1</em>');

  // Strikethrough: ~~text~~
  escaped = escaped.replace(/~~([^~]+)~~/g, '<del>$1</del>');

  // Links: [text](url)
  escaped = escaped.replace(
    /\[([^\]]+)\]\(([^)]+)\)/g,
    '<a href="$2" class="aura-link" target="_blank" rel="noopener noreferrer">$1</a>'
  );

  return escaped;
}

/**
 * Serializes rich HTML from a contentEditable element back into raw Markdown string.
 */
export function serializeHtmlToMarkdown(html: string): string {
  let text = html;

  // Replace line break wrappers from browser contenteditable
  text = text.replace(/<br\s*\/?>/gi, '\n');
  text = text.replace(/<div>/gi, '\n').replace(/<\/div>/gi, '');
  text = text.replace(/<p>/gi, '\n').replace(/<\/p>/gi, '');

  // Bold + Italic
  text = text.replace(/<strong><em>(.*?)<\/em><\/strong>/gi, '***$1***');
  text = text.replace(/<em><strong>(.*?)<\/strong><\/em>/gi, '***$1***');
  text = text.replace(/<b><i>(.*?)<\/i><\/b>/gi, '***$1***');
  text = text.replace(/<i><b>(.*?)<\/b><\/i>/gi, '***$1***');

  // Bold
  text = text.replace(/<(?:strong|b)>(.*?)<\/(?:strong|b)>/gi, '**$1**');

  // Italic
  text = text.replace(/<(?:em|i)>(.*?)<\/(?:em|i)>/gi, '*$1*');

  // Strikethrough
  text = text.replace(/<(?:del|s|strike)>(.*?)<\/(?:del|s|strike)>/gi, '~~$1~~');

  // Code
  text = text.replace(/<code[^>]*>(.*?)<\/code>/gi, '`$1`');

  // Links
  text = text.replace(/<a\s+(?:[^>]*?\s+)?href="([^"]*)"[^>]*>(.*?)<\/a>/gi, '[$2]($1)');

  // Strip remaining unknown tags
  text = text.replace(/<[^>]+>/g, '');

  // Decode standard HTML entities
  text = text
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#039;/g, "'")
    .replace(/&nbsp;/g, ' ');

  return text.trim();
}

/**
 * Parses a raw markdown document into semantic blocks for rendering and split synchronization.
 */
export function parseMarkdownBlocks(markdown: string): MarkdownBlock[] {
  const lines = markdown.split('\n');
  const blocks: MarkdownBlock[] = [];
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    // 1. Fenced Code Block
    if (trimmed.startsWith('```')) {
      const language = trimmed.slice(3).trim() || 'text';
      const codeLines: string[] = [];
      const startLine = i;
      i++;
      while (i < lines.length && !lines[i].trim().startsWith('```')) {
        codeLines.push(lines[i]);
        i++;
      }
      // skip ending ```
      if (i < lines.length) i++;
      const rawBlock = lines.slice(startLine, i).join('\n');
      blocks.push({
        id: `block-${startLine}`,
        type: 'code',
        raw: rawBlock,
        lineStart: startLine,
        lineEnd: i - 1,
        language,
        code: codeLines.join('\n'),
      });
      continue;
    }

    // 2. Table detection (| ... |)
    if (trimmed.startsWith('|') && trimmed.endsWith('|') && i + 1 < lines.length) {
      const nextTrimmed = lines[i + 1].trim();
      if (/^\|[\s\-:|]+\|$/.test(nextTrimmed)) {
        const startLine = i;
        const parseRow = (r: string) =>
          r
            .slice(1, -1)
            .split('|')
            .map((c) => c.trim());
        const headers = parseRow(trimmed);
        i += 2; // skip header + divider
        const rows: string[][] = [];
        while (i < lines.length && lines[i].trim().startsWith('|') && lines[i].trim().endsWith('|')) {
          rows.push(parseRow(lines[i].trim()));
          i++;
        }
        const rawBlock = lines.slice(startLine, i).join('\n');
        blocks.push({
          id: `block-${startLine}`,
          type: 'table',
          raw: rawBlock,
          lineStart: startLine,
          lineEnd: i - 1,
          tableHeaders: headers,
          tableRows: rows,
        });
        continue;
      }
    }

    // 3. Horizontal Rule
    if (/^(---|___|\*\*\*)$/.test(trimmed)) {
      blocks.push({
        id: `block-${i}`,
        type: 'divider',
        raw: line,
        lineStart: i,
        lineEnd: i,
      });
      i++;
      continue;
    }

    // 4. Heading (# to ######)
    const headingMatch = line.match(/^(#{1,6})\s+(.*)$/);
    if (headingMatch) {
      blocks.push({
        id: `block-${i}`,
        type: 'heading',
        raw: line,
        lineStart: i,
        lineEnd: i,
        level: headingMatch[1].length,
      });
      i++;
      continue;
    }

    // 5. Callouts & Blockquotes (> [!NOTE], etc.)
    if (trimmed.startsWith('>')) {
      const startLine = i;
      const quoteLines: string[] = [];
      let isCallout = false;
      let calloutType: 'note' | 'tip' | 'important' | 'warning' | 'caution' = 'note';
      let calloutTitle = '';

      const firstQuote = trimmed.replace(/^>\s?/, '');
      const calloutMatch = firstQuote.match(/^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\](?:\s+(.*))?$/i);
      if (calloutMatch) {
        isCallout = true;
        calloutType = calloutMatch[1].toLowerCase() as any;
        calloutTitle = calloutMatch[2] || calloutMatch[1].toUpperCase();
      }

      while (i < lines.length && lines[i].trim().startsWith('>')) {
        quoteLines.push(lines[i].replace(/^>\s?/, ''));
        i++;
      }

      const rawBlock = lines.slice(startLine, i).join('\n');
      if (isCallout) {
        const contentLines = quoteLines.slice(1);
        blocks.push({
          id: `block-${startLine}`,
          type: 'callout',
          raw: rawBlock,
          lineStart: startLine,
          lineEnd: i - 1,
          calloutType,
          calloutTitle,
          code: contentLines.join('\n'),
        });
      } else {
        blocks.push({
          id: `block-${startLine}`,
          type: 'quote',
          raw: rawBlock,
          lineStart: startLine,
          lineEnd: i - 1,
          code: quoteLines.join('\n'),
        });
      }
      continue;
    }

    // 6. Task List Item (- [ ] or - [x])
    const taskMatch = line.match(/^(\s*[-*])\s+\[([ xX])\]\s+(.*)$/);
    if (taskMatch) {
      blocks.push({
        id: `block-${i}`,
        type: 'task',
        raw: line,
        lineStart: i,
        lineEnd: i,
        taskChecked: taskMatch[2].toLowerCase() === 'x',
      });
      i++;
      continue;
    }

    // 7. Bullet List Item (- or *)
    const bulletMatch = line.match(/^(\s*[-*])\s+(.*)$/);
    if (bulletMatch) {
      blocks.push({
        id: `block-${i}`,
        type: 'bullet',
        raw: line,
        lineStart: i,
        lineEnd: i,
      });
      i++;
      continue;
    }

    // 8. Numbered List Item (1. )
    const numberedMatch = line.match(/^(\s*\d+\.)\s+(.*)$/);
    if (numberedMatch) {
      blocks.push({
        id: `block-${i}`,
        type: 'numbered',
        raw: line,
        lineStart: i,
        lineEnd: i,
      });
      i++;
      continue;
    }

    // 9. Empty line
    if (trimmed === '') {
      blocks.push({
        id: `block-${i}`,
        type: 'empty',
        raw: line,
        lineStart: i,
        lineEnd: i,
      });
      i++;
      continue;
    }

    // 10. Default Paragraph
    blocks.push({
      id: `block-${i}`,
      type: 'paragraph',
      raw: line,
      lineStart: i,
      lineEnd: i,
    });
    i++;
  }

  return blocks;
}

/**
 * Toggles a task item checkbox in the markdown text at a specific line index.
 */
export function toggleTaskInMarkdown(markdown: string, lineIndex: number): string {
  const lines = markdown.split('\n');
  if (lineIndex < 0 || lineIndex >= lines.length) return markdown;

  const line = lines[lineIndex];
  if (/^(\s*[-*]\s+\[) \](\s+.*)$/.test(line)) {
    lines[lineIndex] = line.replace(/^(\s*[-*]\s+\[) \](\s+.*)$/, '$1x]$2');
  } else if (/^(\s*[-*]\s+\[)[xX]\](\s+.*)$/.test(line)) {
    lines[lineIndex] = line.replace(/^(\s*[-*]\s+\[)[xX]\](\s+.*)$/, '$1 ]$2');
  }

  return lines.join('\n');
}
