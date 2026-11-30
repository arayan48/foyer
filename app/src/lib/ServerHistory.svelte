<script lang="ts">
  import { call, type Conn, type Server } from "./api"

  let { conn, server }: { conn: Conn; server: Server } = $props()

  type Sample = { t: number; cpu: number; mem_mb: number; players: number }
  let samples = $state<Sample[]>([])
  let span = $state(3600)
  // id seul : la liste est rafraîchie toutes les 2 s
  const id = $derived(server.id)
  $effect(() => {
    const load = () => call<Sample[]>(conn, `/api/servers/${id}/history`).then((s) => (samples = s)).catch(() => {})
    load()
    const t = setInterval(load, 60_000)
    return () => clearInterval(t)
  })

  const now = $derived(samples.length ? Math.max(Date.now() / 1000, samples[samples.length - 1].t) : Date.now() / 1000)
  const shown = $derived(samples.filter((s) => s.t > now - span))
  const charts = $derived([
    { label: "Processeur", max: 100, unit: " %", get: (s: Sample) => s.cpu },
    { label: "Mémoire", max: server.ram_mb, unit: " Mo", get: (s: Sample) => s.mem_mb },
    ...(server.game === "minecraft" ? [{ label: "Joueurs", max: Math.max(server.max_players ?? 0, 1, ...shown.map((s) => s.players)), unit: "", get: (s: Sample) => s.players }] : []),
  ])
  // pas de ligne entre deux échantillons séparés de plus de 2 min (serveur arrêté)
  function path(get: (s: Sample) => number, max: number) {
    let d = ""
    let prev = 0
    for (const s of shown) {
      const x = ((s.t - (now - span)) / span) * 300
      const y = 60 - (Math.min(get(s), max) / max) * 58
      d += `${s.t - prev > 120 ? "M" : "L"}${x.toFixed(1)},${y.toFixed(1)} `
      prev = s.t
    }
    return d
  }
</script>

<div class="head">
  <h3>Historique</h3>
  <div class="seg" role="radiogroup" aria-label="Période">
    {#each [[3600, "1 h"], [86400, "24 h"]] as [v, l]}
      <button type="button" role="radio" aria-checked={span === v} onclick={() => (span = v as number)}>{l}</button>
    {/each}
  </div>
</div>
{#if shown.length < 2}
  <p class="empty">Pas encore de mesures sur cette période. Une par minute quand le serveur tourne.</p>
{:else}
  <div class="charts">
    {#each charts as c}
      <figure>
        <figcaption><span>{c.label}</span><strong class="num">{Math.round(c.get(shown[shown.length - 1]))}{c.unit}</strong></figcaption>
        <svg viewBox="0 0 300 60" preserveAspectRatio="none" role="img" aria-label="{c.label} sur {span === 3600 ? 'la dernière heure' : 'les dernières 24 h'}">
          <path d={path(c.get, c.max)} />
        </svg>
      </figure>
    {/each}
  </div>
{/if}

<style>
  .head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .seg { display: inline-flex; border: 1px solid var(--line); border-radius: 8px; overflow: hidden; }
  .seg button { height: 28px; padding: 0 12px; border: 0; border-left: 1px solid var(--line); background: none; color: var(--muted); font-size: 0.85rem; cursor: pointer; }
  .seg button:first-child { border-left: 0; }
  .seg button:hover { color: var(--ink); background: var(--surface-2); }
  .seg button[aria-checked="true"] { background: var(--surface-2); color: var(--ink); box-shadow: inset 0 -2px 0 var(--primary); }
  .charts { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 16px 24px; margin: 8px 0 4px; }
  figure { margin: 0; display: grid; gap: 6px; }
  figcaption { display: flex; justify-content: space-between; color: var(--muted); font-size: 0.8rem; }
  figcaption strong { color: var(--ink); font-weight: 600; }
  .num { font-variant-numeric: tabular-nums; }
  svg { width: 100%; height: 60px; overflow: visible; }
  path { fill: none; stroke: var(--primary); stroke-width: 1.5; vector-effect: non-scaling-stroke; stroke-linejoin: round; }
  .empty { color: var(--faint); font-size: 0.85rem; }
</style>
