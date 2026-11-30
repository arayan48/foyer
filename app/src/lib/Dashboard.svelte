<script module lang="ts">
  // historique gardé hors du composant : il survit quand on change de page
  const N = 60 // 60 relevés × 2 s = 2 min
  const hist: { cpu: number[]; mem: number[]; srv: Record<string, number[]> } = { cpu: [], mem: [], srv: {} }
  const push = (a: number[], v: number) => { a.push(v); if (a.length > N) a.shift() }
</script>

<script lang="ts">
  import { Play, Square, Plus, TriangleAlert, Cpu, MemoryStick, HardDrive } from 'lucide-svelte'
  import { untrack } from 'svelte'
  import GameMark from './GameMark.svelte'
  import { GAMES, STATUS, bytes, type Host, type Server } from './api'

  let { servers, sys, loading, onopen, onaction, onnew }: {
    servers: Server[]
    sys: Host | null
    loading: boolean
    onopen: (s: Server) => void
    onaction: (s: Server, a: 'start' | 'stop') => void
    onnew: () => void
  } = $props()

  const live = (s: Server) => s.status === 'running' || s.status === 'starting'
  const MB = 1024 ** 2

  let tick = $state(0) // force le rafraîchissement des courbes
  $effect(() => {
    if (!sys) return
    push(hist.cpu, sys.cpu)
    push(hist.mem, (sys.mem_used / sys.mem_total) * 100)
    for (const s of servers) push((hist.srv[s.id] ??= []), live(s) ? s.cpu : 0)
    untrack(() => tick++) // sinon l'effet se relance lui-même
  })

  const off = (s: Server) => s.status === 'stopped' || s.status === 'error'
  const up = $derived(servers.filter((s) => !off(s)))
  const down = $derived(servers.filter(off))
  const diskPct = $derived(sys?.disk_total ? (1 - sys.disk_free / sys.disk_total) * 100 : 0)
  // moins de 10 % ou de 5 Go libres
  const diskLow = $derived(!!sys?.disk_total && (diskPct > 90 || sys.disk_free < 5 * 1024 ** 3))
  const memPct = $derived(sys ? (sys.mem_used / sys.mem_total) * 100 : 0)

  // répartition de la RAM : chaque serveur en marche, le reste de la machine, le libre
  const ramParts = $derived.by(() => {
    if (!sys) return []
    const srv = up.filter((s) => s.mem > 0).map((s, i) => ({ label: s.name, v: s.mem, cls: `s${i % 4}` }))
    const used = srv.reduce((a, p) => a + p.v, 0)
    return [...srv, { label: 'Système et autres', v: Math.max(0, sys.mem_used - used), cls: 'other' }]
  })

  const alerts = $derived.by(() => {
    const a: { lvl: 'err' | 'warn'; text: string; s?: Server }[] = []
    for (const s of servers) {
      if (s.status === 'error') a.push({ lvl: 'err', text: `${s.name} s'est arrêté sur une erreur`, s })
      else if (s.status === 'installing') a.push({ lvl: 'warn', text: `${s.name} est en cours d'installation`, s })
      else if (live(s) && s.mem > s.ram_mb * MB * 0.9) a.push({ lvl: 'warn', text: `${s.name} utilise presque toute sa RAM (${bytes(s.mem)} sur ${bytes(s.ram_mb * MB)})`, s })
    }
    if (sys) {
      const promised = up.reduce((n, s) => n + s.ram_mb * MB, 0)
      if (promised > sys.mem_total) a.push({ lvl: 'warn', text: `Les serveurs en marche peuvent demander ${bytes(promised)}, la machine n'en a que ${bytes(sys.mem_total)}` })
      if (diskLow) a.push({ lvl: diskPct > 95 || sys.disk_free < 1024 ** 3 ? 'err' : 'warn', text: `Disque des données presque plein : ${bytes(sys.disk_free)} libres sur ${bytes(sys.disk_total)}` })
      if (sys.cpu > 90) a.push({ lvl: 'warn', text: `Processeur saturé (${Math.round(sys.cpu)} %)` })
    }
    return a
  })

  // tracé d'une courbe 0-100 dans une boîte w×h
  function path(v: number[], w: number, h: number, close = false) {
    if (v.length < 2) return ''
    // étire les relevés sur toute la largeur, même au démarrage
    const x = (i: number) => (i / (v.length - 1)) * w
    const y = (n: number) => h - (Math.min(100, Math.max(0, n)) / 100) * h
    const d = v.map((n, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(n).toFixed(1)}`).join('')
    return close ? `${d}L${x(v.length - 1).toFixed(1)},${h}L${x(0).toFixed(1)},${h}Z` : d
  }
</script>

<header>
  <div>
    <h1>Tableau de bord</h1>
    <p class="sub">{alerts.length ? `${alerts.length} point${alerts.length > 1 ? 's' : ''} à surveiller` : `${servers.length} serveur${servers.length > 1 ? 's' : ''}`}</p>
  </div>
  <button class="btn primary" onclick={onnew}><Plus size={16} /> Nouveau serveur</button>
</header>

{#if alerts.length}
  <ul class="alerts" aria-label="À surveiller">
    {#each alerts as a}
      <li class={a.lvl}>
        <TriangleAlert size={15} />
        {#if a.s}
          <button class="link" onclick={() => onopen(a.s!)}>{a.text}</button>
        {:else}
          <span>{a.text}</span>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<h2 class="title first">Machine</h2>
<div class="grid">
  <!-- Machine : courbes en direct -->
  <section class="card machine" aria-label="Activité de la machine">
    <div class="chart">
      <div class="head">
        <span class="lbl"><Cpu size={14} /> Processeur</span>
        <strong>{sys ? Math.round(sys.cpu) : '–'} %</strong>
      </div>
      {#key tick}
        <svg viewBox="0 0 300 80" preserveAspectRatio="none" aria-hidden="true">
          <path class="area" d={path(hist.cpu, 300, 80, true)} />
          <path class="line" d={path(hist.cpu, 300, 80)} />
        </svg>
      {/key}
      <span class="axis">2 dernières minutes</span>
    </div>
    <div class="chart">
      <div class="head">
        <span class="lbl"><MemoryStick size={14} /> Mémoire</span>
        <strong>{sys ? `${bytes(sys.mem_used)} / ${bytes(sys.mem_total)}` : '–'}</strong>
      </div>
      {#key tick}
        <svg viewBox="0 0 300 80" preserveAspectRatio="none" aria-hidden="true">
          <path class="area alt" d={path(hist.mem, 300, 80, true)} />
          <path class="line alt" d={path(hist.mem, 300, 80)} />
        </svg>
      {/key}
      <span class="axis">{Math.round(memPct)} % utilisés</span>
    </div>
  </section>

  <!-- Qui prend la RAM -->
  <section class="card ram" aria-label="Répartition de la mémoire">
    <h3>Qui utilise la mémoire</h3>
    {#if sys}
      <div class="stack" role="img" aria-label="Mémoire utilisée par serveur">
        {#each ramParts as p}
          <span class={p.cls} style:flex-grow={p.v} title="{p.label} : {bytes(p.v)}"></span>
        {/each}
        <span class="free" style:flex-grow={sys.mem_total - sys.mem_used} title="Libre : {bytes(sys.mem_total - sys.mem_used)}"></span>
      </div>
      <ul class="legend">
        {#each ramParts as p}
          <li><i class={p.cls}></i>{p.label}<span>{bytes(p.v)}</span></li>
        {/each}
        <li><i class="free"></i>Libre<span>{bytes(sys.mem_total - sys.mem_used)}</span></li>
      </ul>
      <div class="disk" class:warn={diskLow}>
        <span class="lbl"><HardDrive size={14} /> Disque</span>
        <span class="bar"><span style:width="{diskPct}%"></span></span>
        <span class="num">{bytes(sys.disk_free)} libres</span>
      </div>
    {:else}
      <div class="skeleton"></div>
    {/if}
  </section>
</div>

<!-- En marche : une tuile par serveur avec sa courbe -->
<h2 class="title">En marche <span class="count">{up.length}</span></h2>
{#if loading}
  <div class="tiles"><div class="tile skeleton"></div></div>
{:else if up.length === 0}
  <p class="sub">Aucun serveur en marche.</p>
{:else}
  <div class="tiles">
    {#each up as s (s.id)}
      <article class="tile">
        <button class="open" onclick={() => onopen(s)} aria-label="Ouvrir {s.name}">
          <GameMark game={s.game} size={32} />
          <span><strong>{s.name}</strong><span class="meta">{GAMES[s.game].label} · port {s.port}</span></span>
        </button>
        {#key tick}
          <svg viewBox="0 0 200 36" preserveAspectRatio="none" aria-hidden="true">
            <path class="line" d={path(hist.srv[s.id] ?? [], 200, 36)} />
          </svg>
        {/key}
        <div class="foot">
          <span class="num">{Math.round(s.cpu)} % processeur</span>
          <span class="num">{bytes(s.mem)} / {bytes(s.ram_mb * MB)}</span>
          {#if s.status === 'running'}
            <button class="btn stop" onclick={() => onaction(s, 'stop')} aria-label="Arrêter {s.name}"><Square size={13} /> Arrêter</button>
          {:else}
            <span class="status">{STATUS[s.status]}</span>
          {/if}
        </div>
      </article>
    {/each}
  </div>
{/if}

<!-- Arrêtés : une ligne compacte, juste de quoi relancer -->
{#if down.length}
  <h2 class="title">À l'arrêt <span class="count">{down.length}</span></h2>
  <div class="downs">
    {#each down as s (s.id)}
      <div class="down" class:err={s.status === 'error'}>
        <button class="open" onclick={() => onopen(s)} aria-label="Ouvrir {s.name}">
          <GameMark game={s.game} size={36} />
          <span><strong>{s.name}</strong><span class="meta">{GAMES[s.game].label} · port {s.port}</span></span>
        </button>
        <span class="badge" class:err={s.status === 'error'}><i></i>{STATUS[s.status]}</span>
        <button class="btn start" onclick={() => onaction(s, 'start')} aria-label="Démarrer {s.name}"><Play size={14} /> Démarrer</button>
      </div>
    {/each}
  </div>
{/if}

<style>
  header { display: flex; justify-content: space-between; align-items: center; gap: 16px; margin-bottom: 24px; }
  .sub { color: var(--muted); }
  /* titres de section discrets, comme ceux de la barre latérale : ils structurent sans encadrer */
  h2.title { font-size: 0.72rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.08em; color: var(--faint); margin: 36px 0 12px; display: flex; align-items: center; gap: 8px; }
  h2.title.first { margin-top: 8px; }
  h3 { font-size: 0.93rem; font-weight: 600; margin: 0 0 12px; }
  .count { font-size: 0.79rem; color: var(--muted); background: var(--surface-2); border-radius: 99px; padding: 1px 8px; font-weight: 500; }
  .lbl { display: inline-flex; align-items: center; gap: 6px; color: var(--muted); font-size: 0.79rem; }
  .num { font-variant-numeric: tabular-nums; color: var(--muted); font-size: 0.86rem; }
  .meta { color: var(--muted); font-size: 0.79rem; font-weight: 400; }
  .skeleton { background: var(--surface-2); border-radius: var(--r); min-height: 60px; }

  .grid { display: grid; grid-template-columns: 1fr; gap: 10px; align-items: stretch; }
  .grid > .card { margin-top: 0; }
  .chart { display: flex; flex-direction: column; }
  .chart svg { flex: 1; min-height: 80px; }
  .card { background: none; border: 0; border-radius: 0; box-shadow: none; padding: 6px 0 14px; animation: in 300ms var(--ease) both; }
  .machine { display: grid; grid-template-columns: 1fr 1fr; gap: 32px; }
  .machine .chart + .chart { padding-left: 32px; border-left: 1px solid var(--line-soft); }
  .ram { grid-column: 1 / -1; }

  .chart .head { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
  .chart strong { white-space: nowrap; font-size: 1.13rem; font-weight: 600; font-variant-numeric: tabular-nums; }
  .chart svg { display: block; width: 100%; height: 80px; margin-top: 10px; }
  .axis { color: var(--muted); font-size: 0.72rem; }
  .line { fill: none; stroke: var(--primary); stroke-width: 2; vector-effect: non-scaling-stroke; stroke-linejoin: round; }
  .area { fill: color-mix(in oklch, var(--primary) 18%, transparent); }
  .line.alt { stroke: var(--ok); }
  .area.alt { fill: color-mix(in oklch, var(--ok) 15%, transparent); }

  .alerts { list-style: none; margin: 0 0 12px; padding: 0; display: grid; gap: 6px; }
  .alerts li { display: flex; gap: 8px; align-items: flex-start; font-size: 0.86rem; }
  .alerts li :global(svg) { flex: none; margin-top: 2px; }
  .alerts li.warn :global(svg) { color: var(--warn); }
  .alerts li.err :global(svg) { color: var(--err); }
  .link { border: 0; background: none; color: inherit; text-align: left; padding: 0; cursor: pointer; font: inherit; text-decoration: underline; text-decoration-color: var(--line); text-underline-offset: 3px; }
  .link:hover { text-decoration-color: var(--primary); }
  .link:focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; border-radius: 4px; }

  .stack { display: flex; height: 14px; border-radius: 7px; overflow: hidden; gap: 2px; background: var(--surface-2); }
  .stack span { flex-basis: 0; transition: flex-grow 400ms var(--ease); }
  .s0 { background: var(--primary); }
  .s1 { background: var(--ok); }
  .s2 { background: var(--warn); }
  .s3 { background: oklch(0.72 0.12 250); }
  .other { background: var(--muted); opacity: 0.5; }
  .free { background: var(--surface-2); }
  .legend { list-style: none; margin: 12px 0 0; padding: 0; display: flex; flex-wrap: wrap; gap: 6px 18px; font-size: 0.86rem; }
  .legend li { display: flex; align-items: center; gap: 6px; }
  .legend i { width: 9px; height: 9px; border-radius: 3px; }
  .legend i.free { box-shadow: inset 0 0 0 1px var(--line); }
  .legend span { color: var(--muted); font-variant-numeric: tabular-nums; }
  .disk { display: grid; grid-template-columns: auto 1fr auto; align-items: center; gap: 12px; margin-top: 18px; }
  .bar { height: 4px; border-radius: 2px; background: var(--surface-2); overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--primary); transition: width 400ms var(--ease); }
  .disk.warn .bar span { background: var(--warn); }
  .disk.warn .num { color: var(--warn); }

  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 12px; }
  .tile { background: none; border: 0; border-radius: var(--r-lg); box-shadow: none; padding: 10px; transition: background 150ms var(--ease); display: grid; gap: 8px; animation: in 300ms var(--ease) both; }
  .tile:hover { background: oklch(1 0 0 / 0.04); }
  .tile.skeleton { min-height: 140px; }
  .tile svg, .foot { padding-inline: 4px; }
  .tile svg { width: 100%; box-sizing: border-box; height: 36px; display: block; }
  .open { display: flex; align-items: center; gap: 10px; border: 0; background: none; color: inherit; cursor: pointer; text-align: left; padding: 4px; border-radius: 8px; min-width: 0; font: inherit; transition: background 150ms; }
  .open:hover { background: oklch(1 0 0 / 0.04); }
  .open:focus-visible { outline: 2px solid var(--primary); outline-offset: 1px; }
  .open > span { display: grid; min-width: 0; }
  .open strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .foot { display: flex; align-items: center; gap: 12px; }
  .foot .btn { margin-left: auto; height: 2rem; }
  .stop:hover { border-color: var(--err); color: var(--err); }
  .stop :global(svg) { fill: currentColor; }
  .status { margin-left: auto; color: var(--warn); font-size: 0.79rem; }

  .downs { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 400px), 1fr)); gap: 10px; }
  .down .meta { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .down .open { min-width: 0; }
  .down { display: flex; align-items: center; gap: 10px; padding: 8px 10px 8px 8px; background: none; border: 0; border-radius: var(--r-lg); box-shadow: none; transition: background 150ms var(--ease); }
  .down:hover { background: oklch(1 0 0 / 0.04); }
  .down .open { flex: 1; }
  .down.err { background: oklch(0.7 0.18 25 / 0.07); }
  .start { flex: none; }
  .start:hover { border-color: var(--ok); color: var(--ok); }
  .start :global(svg) { fill: currentColor; }

  @keyframes in { from { opacity: 0; translate: 0 6px; } }
  @media (prefers-reduced-motion: reduce) { .card, .tile { animation: none; } }
  @media (max-width: 800px) { .grid, .machine { grid-template-columns: 1fr; } .machine .chart + .chart { padding-left: 0; border-left: 0; } }
</style>
