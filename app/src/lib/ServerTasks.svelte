<script lang="ts">
  import { onMount } from 'svelte'
  import { Archive, ListChecks, Plus, Trash2 } from 'lucide-svelte'
  import SubPages from './SubPages.svelte'
  import SaveBar from './SaveBar.svelte'
  import { call, type Conn, type Server } from './api'

  let { conn, server }: { conn: Conn; server: Server } = $props()

  type Kind = 'backup' | 'restart' | 'command' | 'message'
  // at et every en minutes, heure de la machine du serveur
  type Task = { id: number; kind: Kind; at: number; every: number; days: number; text: string; keep: number; on: boolean }

  const KINDS: Record<Kind, string> = { backup: 'Sauvegarde', restart: 'Redémarrage', command: 'Commande', message: 'Message aux joueurs' }
  const REPEAT: [number, string][] = [[0, 'Une fois par jour'], [30, 'Toutes les 30 min'], [60, 'Toutes les heures'], [120, 'Toutes les 2 h'], [360, 'Toutes les 6 h'], [720, 'Toutes les 12 h']]
  const pages = [
    { id: 'backup', label: 'Sauvegarde auto', icon: Archive },
    { id: 'tasks', label: 'Tâches', icon: ListChecks },
  ]
  let page = $state('backup')

  const base = $derived(`/api/servers/${server.id}/tasks`)
  let tasks = $state<Task[] | null>(null)
  let error = $state('')
  let busy = $state(false)

  const hhmm = (m: number) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`
  const minutes = (s: string) => { const [h, m] = s.split(':').map(Number); return h * 60 + m }

  // sauvegarde auto = la première tâche de sauvegarde
  const auto = $derived(tasks?.find((t) => t.kind === 'backup'))
  const blank = () => ({ on: auto?.on ?? false, time: hhmm(auto?.at ?? 240), keep: auto?.keep ?? 7 })
  let saved = $state(blank())
  let f = $state(blank())
  const dirty = $derived(JSON.stringify(f) !== JSON.stringify(saved))
  const others = $derived(tasks?.filter((t) => t !== auto) ?? [])

  async function load() {
    tasks = await call<Task[]>(conn, base)
    saved = blank()
    f = blank()
  }
  onMount(() => { load().catch((e) => (error = (e as Error).message)) })

  async function act(fn: () => Promise<unknown>) {
    busy = true
    error = ''
    try { await fn(); await load() } catch (e) { error = (e as Error).message } finally { busy = false }
  }
  const send = (method: string, path: string, t?: Partial<Task>) => call(conn, base + path, { method, headers: { 'Content-Type': 'application/json' }, body: t && JSON.stringify(t) })

  function saveAuto() {
    const t = { kind: 'backup' as Kind, at: minutes(f.time), every: 0, days: 0, text: '', keep: f.keep, on: f.on }
    act(() => (auto ? send('PUT', `/${auto.id}`, t) : send('POST', '', t)))
  }

  // nouvelle tâche
  let n = $state({ kind: 'restart' as Kind, time: '05:00', every: 0, text: '' })
  const needsText = $derived(n.kind === 'command' || n.kind === 'message')
  function add() {
    act(async () => {
      await send('POST', '', { kind: n.kind, at: minutes(n.time), every: n.every, days: 0, text: n.text.trim(), keep: 7, on: true })
      n.text = ''
    })
  }
  const describe = (t: Task) => (t.every ? `${REPEAT.find(([v]) => v === t.every)?.[1] ?? `Toutes les ${t.every} min`} dès ${hhmm(t.at)}` : `Tous les jours à ${hhmm(t.at)}`)
</script>

<SubPages {pages} bind:page label="Planification">
  {#if page === 'backup'}
    <h2>Sauvegarde auto</h2>
    <p class="lead">À l'heure de la machine du serveur, même s'il tourne.</p>
    {#if tasks}
      <div class="card">
        <label class="row">
          <div><strong>Sauvegarder chaque jour</strong><small>{f.on ? `Tous les jours à ${f.time}, les ${f.keep} dernières gardées.` : 'Désactivée.'}</small></div>
          <input type="checkbox" class="switch" bind:checked={f.on} aria-label="Sauvegarder chaque jour" />
        </label>
        <label class="row">
          <div><strong>Heure</strong></div>
          <input class="input time" type="time" bind:value={f.time} disabled={!f.on} required />
        </label>
        <label class="row">
          <div><strong>Garder</strong><small>Les plus anciennes s'effacent. Les manuelles restent.</small></div>
          <span class="val"><input class="input count" type="number" min="1" max="100" bind:value={f.keep} disabled={!f.on} /> sauvegardes</span>
        </label>
      </div>
    {/if}
  {:else}
    <h2>Tâches</h2>
    <p class="lead">Redémarrage, commande et message : seulement quand le serveur tourne.</p>
    {#if others.length}
      <ul>
        {#each others as t (t.id)}
          <li>
            <span class="who"><strong>{KINDS[t.kind]}{t.text ? ` : ${t.text}` : ''}</strong><small>{describe(t)}</small></span>
            <input type="checkbox" class="switch" checked={t.on} disabled={busy} aria-label="Activer : {KINDS[t.kind]}" onchange={(e) => act(() => send('PUT', `/${t.id}`, { ...t, on: (e.target as HTMLInputElement).checked }))} />
            <button class="btn icon ghost danger" disabled={busy} title="Effacer" aria-label="Effacer la tâche" onclick={() => act(() => send('DELETE', `/${t.id}`))}><Trash2 size={15} /></button>
          </li>
        {/each}
      </ul>
    {:else if tasks}
      <p class="muted">Aucune tâche.</p>
    {/if}
    <h3>Ajouter</h3>
    <form class="add" onsubmit={(e) => { e.preventDefault(); add() }}>
      <select class="input" bind:value={n.kind} aria-label="Type">
        {#each Object.entries(KINDS) as [k, l]}<option value={k}>{l}</option>{/each}
      </select>
      <select class="input" bind:value={n.every} aria-label="Répétition">
        {#each REPEAT as [v, l]}<option value={v}>{l}</option>{/each}
      </select>
      <input class="input time" type="time" bind:value={n.time} aria-label={n.every ? 'À partir de' : 'Heure'} required />
      {#if needsText}<input class="input text" bind:value={n.text} maxlength="500" placeholder={n.kind === 'command' ? 'time set day' : 'Redémarrage dans 5 minutes'} aria-label={n.kind === 'command' ? 'Commande' : 'Message'} required />{/if}
      <button class="btn primary" disabled={busy || (needsText && !n.text.trim())}><Plus size={15} /> Ajouter</button>
    </form>
    {#if error}<p class="err-text" role="alert">{error}</p>{/if}
  {/if}
</SubPages>

{#if page === 'backup'}
  <SaveBar {dirty} {busy} {error} onsave={saveAuto} onreset={() => { f = { ...saved }; error = '' }} />
{/if}

<style>
  .time { width: 110px; justify-self: end; }
  .count { width: 72px; }
  .val { display: inline-flex; align-items: center; gap: 8px; color: var(--muted); justify-self: end; }
  ul { list-style: none; margin: 0 0 8px; padding: 0; }
  li { display: flex; align-items: center; gap: 12px; padding: 12px 0; }
  .who { display: grid; flex: 1; min-width: 0; }
  .who strong { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .who small, .muted { color: var(--muted); }
  .add { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .add .text { flex: 1; min-width: 200px; }
  .err-text { margin-top: 12px; }
</style>
