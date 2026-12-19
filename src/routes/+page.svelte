<script lang="ts">
  import { onMount } from "svelte";
  import { getAppInfo, isAppErrorPayload } from "$lib/services/app";
  import type { AppInfo, AppErrorPayload } from "$lib/types";

  let info = $state<AppInfo | null>(null);
  let error = $state<AppErrorPayload | null>(null);

  onMount(async () => {
    try {
      info = await getAppInfo();
    } catch (e) {
      error = isAppErrorPayload(e)
        ? e
        : { code: "unknown", message: String(e) };
    }
  });
</script>

<main>
  <h1>AkaPlayer</h1>

  {#if info}
    <p class="meta">v{info.version} · {info.platform}</p>
  {:else if error}
    <p class="error">{error.code}: {error.message}</p>
  {:else}
    <p class="meta">Starting…</p>
  {/if}
</main>

<style>
  :global(html, body) {
    margin: 0;
    height: 100%;
    background: #121214;
    color: #e6e6ea;
    font-family: Inter, system-ui, Cantarell, sans-serif;
  }

  main {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
  }

  h1 {
    font-weight: 600;
    letter-spacing: 0.02em;
    margin: 0;
  }

  .meta {
    margin: 0;
    color: #8a8a94;
    font-size: 0.9rem;
  }

  .error {
    margin: 0;
    color: #e07a7a;
    font-size: 0.9rem;
  }
</style>
