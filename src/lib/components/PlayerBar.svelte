<script lang="ts">
  import Icon from "./Icon.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { formatTime } from "$lib/format";

  let dragging = $state(false);
  let dragValue = $state(0);

  const hasQueue = $derived(player.state.queue.length > 0);
  const duration = $derived(player.durationMs);
  const canSeek = $derived(duration !== null && player.state.status !== "stopped");
  const shownPosition = $derived(dragging ? dragValue : player.positionMs);
</script>

<footer class="player" aria-label="Player">
  <div class="now">
    <div class="art" aria-hidden="true"><Icon name="library" size={20} /></div>
    <span class={["title", { idle: !player.current }]}>
      {player.current?.title ?? "Nothing playing"}
    </span>
  </div>

  <div class="center">
    <div class="buttons">
      <button type="button" disabled={!hasQueue} onclick={player.prev} aria-label="Previous">
        <Icon name="prev" />
      </button>
      <button
        type="button"
        class="play"
        disabled={!hasQueue}
        onclick={player.toggle}
        aria-label={player.isPlaying ? "Pause" : "Play"}
      >
        <Icon name={player.isPlaying ? "pause" : "play"} size={22} />
      </button>
      <button type="button" disabled={!hasQueue} onclick={player.next} aria-label="Next">
        <Icon name="next" />
      </button>
    </div>
    <div class="seek">
      <span class="time">{formatTime(player.current ? shownPosition : null)}</span>
      <input
        type="range"
        min="0"
        max={duration ?? 0}
        step="250"
        value={shownPosition}
        disabled={!canSeek}
        aria-label="Seek"
        oninput={(e) => {
          dragging = true;
          dragValue = Number(e.currentTarget.value);
        }}
        onchange={(e) => {
          player.seek(Number(e.currentTarget.value));
          dragging = false;
        }}
      />
      <span class="time">{formatTime(duration)}</span>
    </div>
  </div>

  <div class="volume">
    <Icon name="volume" size={18} />
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={player.state.volume}
      aria-label="Volume"
      oninput={(e) => player.setVolume(Number(e.currentTarget.value))}
    />
  </div>
</footer>

<style>
  .player {
    grid-area: player;
    display: grid;
    grid-template-columns: 1fr minmax(260px, 520px) 1fr;
    align-items: center;
    gap: var(--space-4);
    padding: 0 var(--space-6);
    background: linear-gradient(180deg, var(--bg-player) 0%, #101014 100%);
    border-top: 1px solid var(--border);
  }

  .now {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
  }

  .art {
    flex: none;
    width: 48px;
    height: 48px;
    display: grid;
    place-items: center;
    border-radius: var(--radius-md);
    background: var(--gradient-art);
    border: 1px solid var(--border);
    color: var(--text-faint);
  }

  .title {
    font-size: var(--text-sm);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .title.idle {
    color: var(--text-dim);
  }

  .center {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .buttons {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: var(--space-3);
  }

  button {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    transition: background var(--dur-fast) ease-out;
  }

  button:hover:not(:disabled) {
    background: var(--surface-hover);
  }

  button.play {
    width: 42px;
    height: 42px;
    background: var(--text);
    color: var(--bg);
  }

  button.play:hover:not(:disabled) {
    background: #ffffff;
  }

  button:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .seek {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .time {
    flex: none;
    width: 40px;
    color: var(--text-faint);
    font-size: 0.75rem;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  input[type="range"] {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }

  input[type="range"]:disabled {
    opacity: 0.35;
  }

  .volume {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    color: var(--text-dim);
  }

  .volume input {
    flex: none;
    width: 110px;
  }

  @media (max-width: 760px) {
    .volume {
      display: none;
    }

    .player {
      grid-template-columns: 1fr minmax(220px, 1fr);
    }
  }
</style>
