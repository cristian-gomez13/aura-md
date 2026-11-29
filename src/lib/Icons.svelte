<script lang="ts">
  interface Props {
    name:
      | 'file'
      | 'folder'
      | 'folder-open'
      | 'plus'
      | 'save'
      | 'export'
      | 'search'
      | 'palette'
      | 'sidebar'
      | 'zen'
      | 'check'
      | 'x'
      | 'heading'
      | 'list-bullet'
      | 'list-number'
      | 'list-task'
      | 'code'
      | 'quote'
      | 'table'
      | 'divider'
      | 'callout'
      | 'chevron-right'
      | 'copy'
      | 'eye'
      | 'settings'
      | 'puzzle'
      | 'download'
      | 'trash'
      | 'refresh';
    size?: number;
    class?: string;
  }

  let { name, size = 16, class: className = '' }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 16 16"
  fill="none"
  xmlns="http://www.w3.org/2000/svg"
  class="aura-icon {className}"
  aria-hidden="true"
>
  {#if name === 'file'}
    <path
      d="M3.5 2C3.5 1.72386 3.72386 1.5 4 1.5H9.5L13 5V13.5C13 13.7761 12.7761 14 12.5 14H4C3.72386 14 3.5 13.7761 3.5 13.5V2Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M9.5 1.5V5H13"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'folder'}
    <path
      d="M2 3.5C2 3.22386 2.22386 3 2.5 3H6L7.5 5H13.5C13.7761 5 14 5.22386 14 5.5V12.5C14 12.7761 13.7761 13 13.5 13H2.5C2.22386 13 2 12.7761 2 12.5V3.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'folder-open'}
    <path
      d="M2 3.5C2 3.22386 2.22386 3 2.5 3H6L7.5 5H13.5C13.7761 5 14 5.22386 14 5.5V7H2V3.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M1.5 13L3.2 7H14.8L13.1 13H1.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'plus'}
    <path
      d="M8 3V13M3 8H13"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'save'}
    <path
      d="M3 2.5C3 2.22386 3.22386 2 3.5 2H11L13.5 4.5V13.5C13.5 13.7761 13.2761 14 13 14H3.5C3.22386 14 3 13.7761 3 13.5V2.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M5 2V5H10V2"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M5.5 9.5H10.5V14H5.5V9.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'export'}
    <path
      d="M8 2V10M8 2L5 5M8 2L11 5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M2.5 9.5V13C2.5 13.2761 2.72386 13.5 3 13.5H13C13.2761 13.5 13.5 13.2761 13.5 13V9.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'search'}
    <circle
      cx="6.5"
      cy="6.5"
      r="4.25"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M9.75 9.75L13.5 13.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'palette'}
    <path
      d="M8 1.5C4.4 1.5 1.5 4.4 1.5 8C1.5 11.6 4.4 14.5 8 14.5C8.8 14.5 9.5 13.8 9.5 13C9.5 12.6 9.3 12.3 9.1 12C8.9 11.7 8.7 11.4 8.7 11C8.7 10.2 9.4 9.5 10.2 9.5H11.5C13.2 9.5 14.5 8.2 14.5 6.5C14.5 3.7 11.6 1.5 8 1.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <circle cx="4.5" cy="6.5" r="0.75" fill="currentColor" />
    <circle cx="7.5" cy="4.5" r="0.75" fill="currentColor" />
    <circle cx="10.5" cy="5.5" r="0.75" fill="currentColor" />
  {:else if name === 'sidebar'}
    <rect
      x="2"
      y="2.5"
      width="12"
      height="11"
      rx="1.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M6 2.5V13.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'zen'}
    <path
      d="M2.5 6V2.5H6M13.5 6V2.5H10M2.5 10V13.5H6M13.5 10V13.5H10"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'check'}
    <path
      d="M3.5 8.25L6.25 11.25L12.5 4.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'x'}
    <path
      d="M4 4L12 12M12 4L4 12"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'heading'}
    <path
      d="M3.5 3.5V12.5M12.5 3.5V12.5M3.5 8H12.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'list-bullet'}
    <circle cx="3.5" cy="4.5" r="1" fill="currentColor" />
    <circle cx="3.5" cy="8" r="1" fill="currentColor" />
    <circle cx="3.5" cy="11.5" r="1" fill="currentColor" />
    <path
      d="M6.5 4.5H13M6.5 8H13M6.5 11.5H13"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'list-number'}
    <path
      d="M3 3.5V6H4M2.5 9H4.5V12.5H2.5"
      stroke="currentColor"
      stroke-width="1.3"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M7 4.5H13M7 8H13M7 11.5H13"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'list-task'}
    <rect
      x="2.5"
      y="3.5"
      width="4"
      height="4"
      rx="0.5"
      stroke="currentColor"
      stroke-width="1.3"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <rect
      x="2.5"
      y="9.5"
      width="4"
      height="4"
      rx="0.5"
      stroke="currentColor"
      stroke-width="1.3"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M9 5.5H13.5M9 11.5H13.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'code'}
    <path
      d="M5.5 4.5L2 8L5.5 11.5M10.5 4.5L14 8L10.5 11.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'quote'}
    <path
      d="M3.5 5.5H6.5V8.5H4.5C4.5 10 5.5 10.5 6.5 10.5V11.5C4 11.5 3 9.5 3 8V5.5H3.5ZM9.5 5.5H12.5V8.5H10.5C10.5 10 11.5 10.5 12.5 10.5V11.5C10 11.5 9 9.5 9 8V5.5H9.5Z"
      fill="currentColor"
    />
  {:else if name === 'table'}
    <rect
      x="2"
      y="2.5"
      width="12"
      height="11"
      rx="1"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M2 6.5H14M6.5 2.5V13.5M10.5 2.5V13.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'divider'}
    <path
      d="M2 8H14"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      stroke-dasharray="2 3"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'callout'}
    <circle
      cx="8"
      cy="8"
      r="6"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M8 5V8.5M8 11H8.01"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'chevron-right'}
    <path
      d="M6 3.5L10.5 8L6 12.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'copy'}
    <rect
      x="5"
      y="5"
      width="8"
      height="8"
      rx="1"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M3 11V3.5C3 3.22386 3.22386 3 3.5 3H11"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'eye'}
    <path
      d="M1.5 8C3 4.5 5.5 3 8 3C10.5 3 13 4.5 14.5 8C13 11.5 10.5 13 8 13C5.5 13 3 11.5 1.5 8Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <circle
      cx="8"
      cy="8"
      r="2.25"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'settings'}
    <circle
      cx="8"
      cy="8"
      r="2.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M8 1.5V3M8 13V14.5M1.5 8H3M13 8H14.5M3.4 3.4L4.5 4.5M11.5 11.5L12.6 12.6M3.4 12.6L4.5 11.5M11.5 4.5L12.6 3.4"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'puzzle'}
    <path
      d="M3.5 4.5C3.5 3.95 3.95 3.5 4.5 3.5H6.5C6.5 2.5 7.2 1.5 8 1.5C8.8 1.5 9.5 2.5 9.5 3.5H11.5C12.05 3.5 12.5 3.95 12.5 4.5V6.5C13.5 6.5 14.5 7.2 14.5 8C14.5 8.8 13.5 9.5 12.5 9.5V11.5C12.5 12.05 12.05 12.5 11.5 12.5H9.5C9.5 13.5 8.8 14.5 8 14.5C7.2 14.5 6.5 13.5 6.5 12.5H4.5C3.95 12.5 3.5 12.05 3.5 11.5V9.5C2.5 9.5 1.5 8.8 1.5 8C1.5 7.2 2.5 6.5 3.5 6.5V4.5Z"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'download'}
    <path
      d="M8 2.5V10.5M8 10.5L5 7.5M8 10.5L11 7.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M2.5 11.5V13.5H13.5V11.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'trash'}
    <path
      d="M3 4H13M5.5 4V2.5H10.5V4M6 7V11M10 7V11M4 4L4.5 13C4.5 13.5 5 14 5.5 14H10.5C11 14 11.5 13.5 11.5 13L12 4"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {:else if name === 'refresh'}
    <path
      d="M2.5 8C2.5 4.96 4.96 2.5 8 2.5C10.5 2.5 12.6 4.1 13.3 6.3M13.5 8C13.5 11.04 11.04 13.5 8 13.5C5.5 13.5 3.4 11.9 2.7 9.7"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
    <path
      d="M13.5 3.5V6.5H10.5M2.5 12.5V9.5H5.5"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {/if}
</svg>

<style>
  .aura-icon {
    display: inline-block;
    vertical-align: middle;
    flex-shrink: 0;
  }
</style>
