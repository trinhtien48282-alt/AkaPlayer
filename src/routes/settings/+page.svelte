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

<header class="page-head"><h1>Settings</h1></header>

<section class="card">
  <h2>About</h2>
  {#if info}
    <dl>
      <dt>Name</dt>
      <dd>{info.name}</dd>
      <dt>Version</dt>
      <dd>{info.version}</dd>
      <dt>Platform</dt>
      <dd>{info.platform}</dd>
    </dl>
  {:else if error}
    <p class="error">{error.code}: {error.message}</p>
  {:else}
    <p class="muted">Loading…</p>
  {/if}
</section>

<style>
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--space-2) var(--space-6);
    margin-top: var(--space-3);
  }

  dt {
    color: var(--text-dim);
    font-size: var(--text-sm);
  }
</style>
