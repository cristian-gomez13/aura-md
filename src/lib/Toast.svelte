<script lang="ts">
  import Icons from './Icons.svelte';
  import type { ToastMessage } from './types';

  interface Props {
    toast: ToastMessage | null;
    onDismiss: () => void;
  }

  let { toast, onDismiss }: Props = $props();
</script>

{#if toast}
  <div class="aura-toast {toast.type}" role="status" aria-live="polite">
    <div class="toast-content">
      <div class="toast-icon">
        {#if toast.type === 'success'}
          <Icons name="check" size={14} />
        {:else if toast.type === 'error'}
          <Icons name="x" size={14} />
        {:else}
          <Icons name="file" size={14} />
        {/if}
      </div>
      <span class="toast-msg">{toast.message}</span>
    </div>

    <div class="toast-actions">
      {#if toast.actionLabel && toast.onAction}
        <button
          type="button"
          class="toast-action-btn"
          onclick={() => {
            toast?.onAction?.();
            onDismiss();
          }}
        >
          {toast.actionLabel}
        </button>
      {/if}
      <button type="button" class="toast-close-btn" onclick={onDismiss} aria-label="Dismiss">
        <Icons name="x" size={12} />
      </button>
    </div>
  </div>
{/if}

<style>
  .aura-toast {
    position: fixed;
    bottom: 38px;
    right: 20px;
    z-index: 2200;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.6rem 0.85rem;
    background: var(--aura-surface);
    border: 1px solid var(--aura-border);
    border-radius: 6px;
    box-shadow: 0 10px 25px -5px rgba(0, 0, 0, 0.4);
    color: var(--aura-text);
    font-size: 0.82rem;
    max-width: 420px;
    animation: toastSlideUp 0.15s cubic-bezier(0.16, 1, 0.3, 1);
  }

  @keyframes toastSlideUp {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .toast-content {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    overflow: hidden;
  }

  .toast-icon {
    display: flex;
    align-items: center;
    color: var(--aura-accent);
    flex-shrink: 0;
  }

  .aura-toast.error .toast-icon {
    color: #f38ba8;
  }

  .toast-msg {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    line-height: 1.3;
  }

  .toast-actions {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    flex-shrink: 0;
  }

  .toast-action-btn {
    background: var(--aura-surface-hover);
    border: 1px solid var(--aura-border-subtle);
    color: var(--aura-accent);
    font-size: 0.75rem;
    font-weight: 600;
    padding: 0.2rem 0.5rem;
    border-radius: 4px;
    cursor: pointer;
  }

  .toast-action-btn:hover {
    background: var(--aura-surface-active);
  }

  .toast-close-btn {
    background: transparent;
    border: none;
    color: var(--aura-text-faint);
    cursor: pointer;
    padding: 0.2rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 3px;
  }

  .toast-close-btn:hover {
    color: var(--aura-text);
    background: var(--aura-surface-hover);
  }
</style>
