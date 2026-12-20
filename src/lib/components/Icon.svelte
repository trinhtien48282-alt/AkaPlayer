<script lang="ts" module>
  export type IconName =
    | "library"
    | "playlists"
    | "now-playing"
    | "settings"
    | "prev"
    | "next"
    | "play"
    | "pause"
    | "plus"
    | "volume";
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.75"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === "library"}
    <path d="M9 18V5l12-2v13" />
    <circle cx="6" cy="18" r="3" />
    <circle cx="18" cy="16" r="3" />
  {:else if name === "playlists"}
    <path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01" />
  {:else if name === "now-playing"}
    <path d="M4 10v4M8 6v12M12 3v18M16 7v10M20 10v4" />
  {:else if name === "settings"}
    <path d="M4 7h9M17 7h3M4 17h3M11 17h9" />
    <circle cx="15" cy="7" r="2" />
    <circle cx="9" cy="17" r="2" />
  {:else if name === "prev"}
    <path d="M19 20 9 12l10-8z" fill="currentColor" />
    <path d="M5 19V5" />
  {:else if name === "next"}
    <path d="M5 4l10 8-10 8z" fill="currentColor" />
    <path d="M19 5v14" />
  {:else if name === "play"}
    <path d="M7 4l13 8-13 8z" fill="currentColor" />
  {:else if name === "pause"}
    <path d="M7 4h3v16H7zM14 4h3v16h-3z" fill="currentColor" />
  {:else if name === "plus"}
    <path d="M12 5v14M5 12h14" />
  {:else if name === "volume"}
    <path d="M11 5 6 9H3v6h3l5 4z" />
    <path d="M15.5 8.5a5 5 0 0 1 0 7" />
  {/if}
</svg>
