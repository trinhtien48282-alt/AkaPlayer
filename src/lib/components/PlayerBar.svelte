<script lang="ts">
  import Icon from "./Icon.svelte";
  // Phase 2: layout only. Controls are disabled because playback does not
  // exist yet. Phase 3 wires them to the Rust audio engine.
</script>

<footer class="player" aria-label="Player">
  <div class="now">
    <div class="art" aria-hidden="true"><Icon name="library" size={20} /></div>
    <span class="title">Nothing playing</span>
  </div>

  <div class="center">
    <div class="buttons">
      <button type="button" disabled aria-label="Previous"><Icon name="prev" /></button>
      <button type="button" class="play" disabled aria-label="Play"><Icon name="play" size={22} /></button>
      <button type="button" disabled aria-label="Next"><Icon name="next" /></button>
    </div>
    <div class="seek">
      <span class="time">--:--</span>
      <input type="range" min="0" max="100" value="0" disabled aria-label="Seek" />
      <span class="time">--:--</span>
    </div>
  </div>

  <div class="volume">
    <Icon name="volume" size={18} />
    <input type="range" min="0" max="100" value="100" disabled aria-label="Volume" />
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
    color: var(--text-dim);
    font-size: var(--text-sm);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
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
