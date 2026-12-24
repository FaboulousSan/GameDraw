<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Monitor, RefreshCw, Maximize2 } from '@lucide/svelte';
  import { tr } from './i18n';
  import { parseWindowPlacement, windowMode, canRecenter, checkpointState, type WindowPlacementDiagnostic } from './window-placement-diagnostic';
  let { langue }: {langue:'fr'|'en'} = $props();
  let view = $state<WindowPlacementDiagnostic|null>(null);
  let busy = $state(false);
  let notice = $state<'none'|'unsupported'|'error'|'recentered'|'notConfirmed'>('none');
  const modeNames = {normal:['Normale','Normal'],maximized:['Maximisée','Maximized'],minimized:['Réduite','Minimized'],fullscreen:['Plein écran','Fullscreen']} as const;
  const saveNames = {pending:['Modification en attente','Pending changes'],saved:['Dernier placement enregistré','Last placement saved'],none:['Aucun point enregistré','No checkpoint yet']} as const;
  async function inspect(recenter=false) {
    if(busy) return;
    busy=true; notice='none';
    try {
      if(recenter) {
        if(!canRecenter(view)) return;
        notice=await invoke<boolean>('recenter_main_window')?'recentered':'notConfirmed';
      }
      const raw=await invoke<unknown>('window_placement_diagnostic');
      view=parseWindowPlacement(raw);
      if(!view) notice=raw===null?'unsupported':'error';
    } catch {view=null;notice='error';}
    finally {busy=false;}
  }
</script>
<div class="placement-card">
  <div class="heading"><Monitor size={20} aria-hidden="true"/><h3>{tr(langue,'Fenêtre et écrans','Window and displays')}</h3></div>
  <p>{tr(langue,'GameDraw mémorise le placement local. Contrôle les écrans détectés ou recentre la fenêtre en cas de problème.','GameDraw remembers local window placement. Check detected displays or recenter the window if needed.')}</p>
  {#if view}
    {@const mode=modeNames[windowMode(view)]}
    {@const saved=saveNames[checkpointState(view)]}
    <dl class="metrics">
      <div><dt>{tr(langue,'Écrans détectés','Detected displays')}</dt><dd>{view.displayCount}</dd></div>
      <div><dt>{tr(langue,'État de la fenêtre','Window state')}</dt><dd>{tr(langue,mode[0],mode[1])}</dd></div>
      <div><dt>{tr(langue,'Zone de déplacement accessible','Drag area reachable')}</dt><dd>{view.reachable?tr(langue,'Oui','Yes'):tr(langue,'Non confirmé','Not confirmed')}</dd></div>
      <div><dt>{tr(langue,'Enregistrement local','Local checkpoint')}</dt><dd>{tr(langue,saved[0],saved[1])}</dd></div>
    </dl>
  {/if}
  <div class="actions">
    <button type="button" disabled={busy} onclick={()=>void inspect()}><RefreshCw size={15} aria-hidden="true"/>{tr(langue,'Vérifier','Check')}</button>
    <button type="button" disabled={busy||!canRecenter(view)} onclick={()=>void inspect(true)}><Maximize2 size={15} aria-hidden="true"/>{tr(langue,'Recentrer sur l’écran principal','Center on primary display')}</button>
  </div>
  <p role="status" aria-live="polite">{busy?tr(langue,'Vérification…','Checking…'):notice==='error'?tr(langue,'Opération non confirmée. Réessaie.','Operation not confirmed. Try again.'):notice==='unsupported'?tr(langue,'Disponible uniquement sous Windows.','Available on Windows only.'):notice==='recentered'?tr(langue,'Recentrage vérifié et enregistré.','Centering verified and saved.'):notice==='notConfirmed'?tr(langue,'Recentrage non effectué.','Window was not recentered.') : ''}</p>
  <p>{tr(langue,'Le recentrage quitte le mode maximisé si nécessaire. Il ne modifie ni tes jeux, ni le démarrage Windows.','Centering exits maximized mode if needed. It changes neither games nor Windows startup.')}</p>
</div>
<style>
.placement-card{display:grid;gap:10px;min-width:0}.heading,.actions{display:flex;align-items:center;gap:10px;flex-wrap:wrap}.heading h3{margin:0;font-size:1rem}.heading :global(svg){color:var(--accent);flex:none}.placement-card p{margin:0;color:var(--muted);font-size:.82rem;overflow-wrap:anywhere}.metrics{margin:0;display:grid;grid-template-columns:repeat(auto-fit,minmax(min(180px,100%),1fr));gap:8px}.metrics div{border:1px solid var(--border);border-radius:8px;padding:10px;min-width:0}.metrics dt{font-size:.75rem;color:var(--muted)}.metrics dd{margin:4px 0 0;font-weight:600;overflow-wrap:anywhere}.actions button{display:inline-flex;align-items:center;gap:6px;border:1px solid var(--border);border-radius:8px;background:var(--input);color:var(--text);padding:8px 12px;max-width:100%;white-space:normal;cursor:pointer}.actions button:disabled{opacity:.55;cursor:default}.actions button:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
</style>
