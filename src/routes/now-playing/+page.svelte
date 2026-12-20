<script lang="ts">
  import EmptyState from "$lib/components/EmptyState.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { formatTime } from "$lib/format";

  const queue = $derived(player.state.queue);
  const speed = $derived(player.state.speed);
</script>

<header class="page-head"><h1>Now Playing</h1></header>

<div class="toolbar">
  <button type="button" class="btn primary" onclick={player.pickFiles}>
    <Icon name="plus" size={16} /> Add files
  </button>
  {#if queue.length > 0}
    <button type="button" class="btn" onclick={player.clearQueue}>Clear queue</button>
  {/if}
</div>

{#if player.message}
  <p class="banner" role="status">{player.message}</p>
{/if}

{#if queue.length === 0}
  <EmptyState
    icon="now-playing"
    title="Nothing playing"
    hint="Add MP3, FLAC, WAV or OGG files to start listening."
  />
{:else}
  <section class="card speed">
    <div class="row">
      <h2>Speed</h2>
      <span class="value">{speed.toFixed(2)}x</span>
      <button
        type="button"
        class="btn reset"
        disabled={speed === 1}
        onclick={() => player.setSpeed(1)}
      >
        Reset
      </button>
    </div>
    <input
      type="range"
      min="0.5"
      max="2"
      step="0.05"
      value={speed}
      aria-label="Playback speed"
      oninput={(e) => player.setSpeed(Number(e.currentTarget.value))}
    />
    <p class="muted">Pitch is preserved.</p>
  </section>

  <ol class="queue" aria-label="Queue">
    {#each queue as item, i (item.id)}
      <li>
        <button
          type="button"
          class={[
            "row-item",
            {
              active: player.state.current_index === i,
              broken: item.error !== null,
            },
          ]}
          aria-current={player.state.current_index === i ? "true" : undefined}
          onclick={() => player.playIndex(i)}
        >
          <span class="lead">
            {#if player.state.current_index === i && player.isPlaying}
              <Icon name="now-playing" size={16} />
            {:else}
              {i + 1}
            {/if}
          </span>
          <span class="name">
            <span class="title">{item.title}</span>
            {#if item.error}<span class="reason">{item.error}</span>{/if}
          </span>
          <span class="dur">{formatTime(item.duration_ms)}</span>
        </button>
      </li>
    {/each}
  </ol>
{/if}

<style>
  .toolbar {
    flex: none;
    display: flex;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .speed {
    flex: none;
    margin-bottom: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .value {
    flex: 1;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }

  .reset {
    height: 30px;
    padding: 0 var(--space-3);
    font-size: var(--text-sm);
  }

  .speed input {
    accent-color: var(--accent);
  }

  .queue {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .row-item {
    width: 100%;
    display: grid;
    grid-template-columns: 28px 1fr auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition: background var(--dur-fast) ease-out;
  }

  .row-item:hover {
    background: var(--surface-hover);
  }

  .row-item.active {
    background: var(--accent-soft);
  }

  .lead {
    display: grid;
    place-items: center;
    color: var(--text-faint);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  .active .lead {
    color: var(--accent);
  }

  .name {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .title {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .reason {
    color: var(--danger);
    font-size: 0.75rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .broken .title {
    color: var(--text-dim);
  }

  .dur {
    color: var(--text-faint);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }
</style>
