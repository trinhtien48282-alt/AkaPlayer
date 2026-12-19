<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";

  let {
    icon,
    title,
    hint,
  }: { icon: IconName; title: string; hint?: string } = $props();
</script>

<div class="empty">
  <div class="badge"><Icon name={icon} size={22} /></div>
  <p class="title">{title}</p>
  {#if hint}<p class="hint">{hint}</p>{/if}
</div>

<style>
  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    text-align: center;
    padding-bottom: var(--space-7);
  }

  .badge {
    width: 52px;
    height: 52px;
    display: grid;
    place-items: center;
    border-radius: var(--radius-lg);
    background: var(--gradient-art);
    border: 1px solid var(--border);
    color: var(--text-dim);
    margin-bottom: var(--space-2);
  }

  .title {
    font-weight: 600;
  }

  .hint {
    color: var(--text-dim);
    font-size: var(--text-sm);
  }
</style>
