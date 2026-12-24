<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { Power, RefreshCw } from '@lucide/svelte';
  import { tr } from './i18n';
  import { createWindowsStartupController, type StartupView } from './windows-startup.mjs';
  let { langue, trayConfigured = false }: {langue:'fr'|'en';trayConfigured?:boolean} = $props();
  let view = $state<StartupView>({busy:false,state:'unknown',error:false});
  const controller = createWindowsStartupController({read:()=>invoke<string>('windows_startup_status'),write:(enabled,minimized)=>invoke<string>('set_windows_startup',{enabled,minimized}),change:next=>view=next});
  let enabled = $derived(view.state==='enabled' || view.state==='enabled-tray');
  onMount(()=>{void controller.refresh();return ()=>controller.dispose();});
</script>
<svelte:window onfocus={() => void controller.refresh()}/>
<div class="startup-card">
  <div class="heading"><Power size={20} aria-hidden="true"/><h3>{tr(langue,'Démarrage Windows','Windows startup')}</h3></div>
  <p>{tr(langue,'Ouvrir GameDraw à la connexion de ton compte Windows.','Open GameDraw when you sign in to Windows.')}</p>
  {#if enabled || view.state === 'disabled'}
    <div class="actions"><span>{tr(langue,'Lancer au démarrage','Launch at startup')}</span><button type="button" class="toggle gd-switch" role="switch" aria-checked={enabled} class:actif={enabled} disabled={view.busy} aria-label={tr(langue,'Lancer GameDraw au démarrage','Launch GameDraw at startup')} onclick={()=>void controller.set(!enabled)}><span class="pastille"></span></button></div>
    {#if enabled}
      <div class="actions startup-modes" role="group" aria-label={tr(langue,'Mode de lancement','Launch mode')}>
        <button type="button" aria-pressed={view.state==='enabled'} disabled={view.busy || view.state==='enabled'} onclick={()=>void controller.set(true,false)}>{tr(langue,'Fenêtre visible','Visible window')}</button>
        <button type="button" aria-pressed={view.state==='enabled-tray'} disabled={view.busy || !trayConfigured || view.state==='enabled-tray'} onclick={()=>void controller.set(true,true)}>{tr(langue,'Zone de notification','System tray')}</button>
      </div>
      {#if !trayConfigured}<p class="startup-warning">{tr(langue,'Active la réduction dans la barre système dans Apparence pour choisir ce mode. Sans icône disponible, la fenêtre reste visible.','Enable minimize to tray in Appearance to select this mode. If no tray icon is available, the window stays visible.')}</p>{/if}
    {/if}
  {:else if view.state === 'stale'}
    <p>{tr(langue,'Le chemin enregistré ne correspond plus à cet exécutable.','The registered path no longer matches this executable.')}</p>
    <p class="startup-warning">{tr(langue,'Une autre édition de GameDraw ou un ancien emplacement peut utiliser cette inscription Windows. Réparer la remplace ; Désactiver la supprime pour toutes les éditions de ce compte.','Another GameDraw edition or a previous location may use this Windows registration. Repair replaces it; Disable removes it for all editions of this account.')}</p>
    <div class="actions"><button type="button" disabled={view.busy} onclick={()=>void controller.set(true)}>{tr(langue,'Réparer le chemin','Repair path')}</button><button type="button" disabled={view.busy} onclick={()=>void controller.set(false)}>{tr(langue,'Désactiver','Disable')}</button></div>
  {/if}
  <p role="status" aria-live="polite">{view.busy?tr(langue,'Vérification…','Checking…'):view.error?tr(langue,'État non confirmé. Réessaie.','State not confirmed. Try again.'):view.state==='unsupported'?tr(langue,'Disponible uniquement sous Windows.','Available on Windows only.'):enabled?tr(langue,'Inscription Windows présente.','Windows registration present.'):view.state==='disabled'?tr(langue,'Inscription Windows absente.','No Windows registration.'):''}</p>
  {#if view.error || view.state==='stale' || enabled || view.state==='disabled'}<button type="button" class="refresh" disabled={view.busy} onclick={()=>void controller.refresh()}><RefreshCw size={14} aria-hidden="true"/>{tr(langue,'Actualiser','Refresh')}</button>{/if}
  <p>{tr(langue,'Windows peut bloquer le lancement dans ses paramètres de démarrage.','Windows may block launch in its startup settings.')}</p>
  <p>{tr(langue,'Le lancement visible reste le choix par défaut. Le démarrage dans le tray nécessite une icône disponible ; sinon la fenêtre reste visible. La réduction dans la barre système à la fermeture est un réglage distinct.','Visible launch remains the default. Tray startup requires an available icon; otherwise the window stays visible. Minimizing to the tray on close is a separate setting.')}</p>
</div>
<style>
.startup-card{display:grid;gap:10px;min-width:0}.heading,.actions{display:flex;align-items:center;gap:10px;flex-wrap:wrap}.heading h3{margin:0;font-size:1rem}.heading :global(svg){color:var(--accent);flex:none}.startup-card p{margin:0;color:var(--muted);font-size:.82rem;overflow-wrap:anywhere}.startup-card .startup-warning{border-inline-start:2px solid var(--accent);padding-inline-start:10px;color:var(--text)}.actions{justify-content:space-between}.actions button:not(.toggle),.refresh{display:inline-flex;align-items:center;gap:6px;border:1px solid var(--border);border-radius:8px;background:var(--input);color:var(--text);padding:8px 12px;max-width:100%;white-space:normal;cursor:pointer}.startup-modes{justify-content:flex-start}.startup-modes button[aria-pressed="true"]{border-color:var(--accent);opacity:1}.refresh{justify-self:start}.startup-card button:disabled{opacity:.55;cursor:default}.startup-card button:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
.toggle{position:relative;display:flex;align-items:center;width:44px;height:26px;flex:none;border:1px solid var(--border);border-radius:999px;background:var(--input);padding:3px;cursor:pointer}.pastille{width:18px;height:18px;border-radius:50%;background:var(--muted)}.toggle.actif{background:var(--accent);justify-content:flex-end}.toggle.actif .pastille{background:var(--card)}
@media(forced-colors:active){.toggle,.refresh,.actions button{border-color:CanvasText}.toggle.actif{outline:2px solid Highlight}.pastille{background:CanvasText}}
</style>
