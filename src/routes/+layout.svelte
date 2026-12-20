<script lang="ts">
  import { onMount } from "svelte";
  import "$lib/styles/global.css";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import PlayerBar from "$lib/components/PlayerBar.svelte";
  import { player } from "$lib/stores/player.svelte";

  let { children } = $props();

  onMount(() => {
    player.init();
    return () => player.destroy();
  });
</script>

<div class="app">
  <Sidebar />
  <main class="content">
    {@render children()}
  </main>
  <PlayerBar />
</div>

<style>
  .app {
    display: grid;
    grid-template-columns: var(--sidebar-w) 1fr;
    grid-template-rows: minmax(0, 1fr) var(--player-h);
    grid-template-areas:
      "side main"
      "player player";
    height: 100%;
    background: var(--gradient-app);
  }

  .content {
    grid-area: main;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    padding: var(--space-6) var(--space-7);
  }

  @media (max-width: 820px) {
    .app {
      grid-template-columns: var(--sidebar-w-compact) 1fr;
    }

    .content {
      padding: var(--space-6) var(--space-4);
    }
  }
</style>
