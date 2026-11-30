<script lang="ts">
  import { Sparkles } from "lucide-svelte"
  import { cmpVersion } from "./api"

  // après une mise à jour : liste les notes de toutes les versions publiées depuis la dernière vue
  let notes = $state<{ v: string; text: string }[]>([])
  let dlg: HTMLDialogElement

  $effect(() => {
    ;(async () => {
      try {
        const { getVersion } = await import("@tauri-apps/api/app")
        const now = await getVersion()
        const seen = localStorage.getItem("foyer-version-vue")
        localStorage.setItem("foyer-version-vue", now)
        if (!seen || cmpVersion(seen, now) >= 0) return // première installation ou rien de neuf
        const list: { tag_name: string; body: string | null }[] = await fetch("https://api.github.com/repos/arayan48/foyer/releases?per_page=100").then((r) => r.json())
        notes = list
          .map((r) => ({ v: r.tag_name.replace(/^v/, ""), text: (r.body ?? "").trim() }))
          .filter((r) => r.text && cmpVersion(r.v, seen) > 0 && cmpVersion(r.v, now) <= 0)
        if (notes.length) dlg.showModal()
      } catch {} // hors Tauri ou hors ligne : rien
    })()
  })
</script>

<dialog class="dialog" bind:this={dlg} onclick={(e) => e.target === dlg && dlg.close()} aria-labelledby="new-title">
  <div class="body">
    <h2 id="new-title"><Sparkles size={18} /> Nouveautés</h2>
    <ul>
      {#each notes as n (n.v)}
        <li><strong>{n.v}</strong><p>{n.text}</p></li>
      {/each}
    </ul>
  </div>
  <div class="foot">
    <button class="btn primary" onclick={() => dlg.close()}>Compris</button>
  </div>
</dialog>

<style>
  .body { padding: 22px 22px 8px; }
  h2 { display: flex; align-items: center; gap: 8px; font-size: 1.05rem; margin-bottom: 14px; color: var(--text); }
  h2 :global(svg) { color: var(--primary); }
  ul { list-style: none; margin: 0; padding: 0; max-height: 55vh; overflow-y: auto; display: grid; gap: 14px; }
  strong { font-size: 0.85rem; color: var(--primary); }
  p { color: var(--muted); font-size: 0.9rem; margin-top: 2px; white-space: pre-line; }
  .foot { display: flex; justify-content: flex-end; padding: 14px 22px; }
</style>
