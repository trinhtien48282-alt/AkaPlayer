<script lang="ts">
  import { page } from "$app/state";
  import Icon, { type IconName } from "./Icon.svelte";

  type Item = { href: string; label: string; icon: IconName };

  const main: Item[] = [
    { href: "/library", label: "Library", icon: "library" },
    { href: "/playlists", label: "Playlists", icon: "playlists" },
    { href: "/now-playing", label: "Now Playing", icon: "now-playing" },
  ];
  const bottom: Item[] = [
    { href: "/settings", label: "Settings", icon: "settings" },
  ];

  const isActive = (href: string) =>
    page.url.pathname === href || page.url.pathname.startsWith(href + "/");
</script>

<aside class="sidebar">
  <div class="brand"><span class="mark">A</span><span class="label">kaPlayer</span></div>

  <nav aria-label="Main">
    <ul>
      {#each main as item}
        <li>
          <a
            href={item.href}
            title={item.label}
            aria-label={item.label}
            aria-current={isActive(item.href) ? "page" : undefined}
          >
            <Icon name={item.icon} />
            <span class="label">{item.label}</span>
          </a>
        </li>
      {/each}
    </ul>
  </nav>

  <nav class="bottom" aria-label="Secondary">
    <ul>
      {#each bottom as item}
        <li>
          <a
            href={item.href}
            title={item.label}
            aria-label={item.label}
            aria-current={isActive(item.href) ? "page" : undefined}
          >
            <Icon name={item.icon} />
            <span class="label">{item.label}</span>
          </a>
        </li>
      {/each}
    </ul>
  </nav>
</aside>

<style>
  .sidebar {
    grid-area: side;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-height: 0;
    padding: var(--space-4) var(--space-3);
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
  }

  .brand {
    display: flex;
    align-items: center;
    padding: var(--space-2) var(--space-3);
    font-weight: 600;
    font-size: 1.05rem;
    letter-spacing: 0.01em;
  }

  .mark {
    color: var(--accent);
  }

  .bottom {
    margin-top: auto;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 40px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-md);
    color: var(--text-dim);
    text-decoration: none;
    transition:
      background var(--dur-fast) ease-out,
      color var(--dur-fast) ease-out;
  }

  a:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  a[aria-current="page"] {
    background: var(--accent-soft);
    color: var(--text);
  }

  a[aria-current="page"] :global(svg) {
    color: var(--accent);
  }

  @media (max-width: 820px) {
    .label {
      display: none;
    }

    .mark {
      font-size: 1.15rem;
    }

    .brand {
      justify-content: center;
      padding: var(--space-2) 0;
    }

    a {
      justify-content: center;
      padding: 0;
    }
  }
</style>
