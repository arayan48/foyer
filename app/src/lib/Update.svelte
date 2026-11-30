<script lang="ts">
  import { RotateCw, X } from 'lucide-svelte'
  import type { Update } from '@tauri-apps/plugin-updater'

  let version = $state('')
  let notes = $state('')
  let progress = $state(0) // 0 à 100
  let ready = $state(false)
  let later = $state(false) // bandeau masqué : l'installation se fera quand Foyer sera caché
  let busy = $state(false)
  let error = $state('')
  let pending: Update | null = null

  async function install(hidden: boolean) {
    busy = true
    error = ''
    try {
      if (hidden) {
        const { invoke } = await import('@tauri-apps/api/core')
        await invoke('restart_hidden') // la nouvelle version redémarre cachée dans la barre
      }
      await pending!.install() // installateur sans fenêtre (installMode « quiet »), qui relance Foyer
      const { relaunch } = await import('@tauri-apps/plugin-process')
      await relaunch()
    } catch {
      error = 'Échec, réessaie plus tard.'
      busy = false
      later = false
    }
  }

  async function check() {
    if (pending) return
    try {
      const { check } = await import('@tauri-apps/plugin-updater')
      const u = await check()
      if (!u) return
      pending = u
      version = u.version
      notes = (u.body ?? '').trim()
      let total = 0
      let done = 0
      await u.download((e) => {
        if (e.event === 'Started') total = e.data.contentLength ?? 0
        else if (e.event === 'Progress' && total) progress = Math.min(100, ((done += e.data.chunkLength) / total) * 100)
      })
      ready = true
    } catch {
      pending = null
      version = ''
    }
  }

  // prête et fenêtre cachée (Foyer dans la barre) : installe en arrière-plan, sans rien demander
  async function background() {
    if (!ready || busy) return
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window')
      if (!(await getCurrentWindow().isVisible())) await install(true)
    } catch {}
  }

  // vérifie au lancement puis toutes les heures, télécharge en fond ; hors Tauri (navigateur), ne fait rien
  $effect(() => {
    check()
    const c = setInterval(check, 3600_000)
    const b = setInterval(background, 60_000)
    return () => { clearInterval(c); clearInterval(b) }
  })
</script>

{#if version && !later}
  <div class="upd" role="status">
    <div class="txt">
      {#if ready}
        <strong>Foyer {version} est prêt</strong>
        {#if error}<span class="err-text">{error}</span>
        {:else}<small>S'installe tout seul quand Foyer est fermé dans la barre.</small>{/if}
      {:else}
        <strong>Téléchargement de Foyer {version}…</strong>
        <span class="bar" aria-label="Progression {Math.round(progress)} %"><span style:width="{progress}%"></span></span>
      {/if}
      {#if notes}<p>{notes}</p>{/if}
    </div>
    {#if ready}
      <button class="btn primary" onclick={() => install(false)} disabled={busy}><RotateCw size={14} /> {busy ? 'Redémarrage…' : 'Redémarrer'}</button>
    {/if}
    <button class="btn ghost icon" onclick={() => (later = true)} aria-label="Plus tard" title="Plus tard"><X size={16} /></button>
  </div>
{/if}

<style>
  .upd {
    position: fixed; right: 20px; bottom: 20px; z-index: var(--z-toast);
    display: flex; align-items: center; gap: 12px; max-width: 420px; padding: 12px 10px 12px 16px;
    background: var(--surface-2); border: 1px solid var(--line); border-radius: var(--r);
    animation: up 200ms var(--ease);
  }
  .txt { display: grid; gap: 4px; min-width: 0; }
  strong { font-size: 0.9rem; }
  small, p { color: var(--muted); font-size: 0.82rem; }
  p { display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .bar { width: 160px; height: 4px; border-radius: 2px; background: var(--surface); overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--primary); transition: width 300ms var(--ease); }
  @keyframes up { from { opacity: 0; transform: translateY(8px); } }
</style>
