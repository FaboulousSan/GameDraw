<script lang="ts">
  import { coverReadDiagnostics } from './api';
  import { compareCoverReads, coverReadReport, type CoverReadInterval } from './cover-read-diagnostics';
  import type { CoverReadDiagnostics } from './cover-read-pool.mjs';
  import { tr, type LangueApp } from './i18n';
  let { langue }: { langue: LangueApp } = $props();
  let snapshot = $state<CoverReadDiagnostics | null>(null);
  let baseline = $state<CoverReadDiagnostics | null>(null);
  let interval = $state<CoverReadInterval | null>(null);
  let copyStatus = $state<'idle'|'ok'|'failed'>('idle');
  let copyPending = $state(false);
  const metrics = $derived(snapshot ? (interval ?? snapshot) : null);
  function capture() {
    snapshot = coverReadDiagnostics();
    interval = baseline ? compareCoverReads(baseline, snapshot) : null;
    copyStatus = 'idle';
  }
  function mark() { baseline = coverReadDiagnostics(); capture(); }
  function clearBaseline() { baseline = null; capture(); }
  async function copy() {
    if (!snapshot || copyPending) return;
    copyPending = true;
    try { await navigator.clipboard.writeText(coverReadReport(snapshot, interval)); copyStatus = 'ok'; }
    catch { copyStatus = 'failed'; }
    finally { copyPending = false; }
  }
  function number(value: number) { return value.toLocaleString(langue, {maximumFractionDigits:0}); }
  function average(ms: number, count: number) { return count ? `${(ms/count).toLocaleString(langue,{maximumFractionDigits:1})} ms` : '—'; }
</script>
<section class="cover-diagnostic" aria-label={tr(langue,'Lectures de secours des jaquettes','Cover fallback reads')}>
  <div class="head"><strong>{tr(langue,'Lectures de secours des jaquettes','Cover fallback reads')}</strong><small>{tr(langue,'Relevé manuel · aucun échantillonnage automatique','Manual snapshot · no automatic sampling')}</small></div>
  <p>{tr(langue,'Ces compteurs ne couvrent que les lectures natives de secours, pas le cache du navigateur ni les images distantes.','Counters cover native fallback reads only, not the browser cache or remote images.')}</p>
  <div class="actions">
    <button type="button" onclick={capture}>{tr(langue,'Relever','Capture')}</button>
    <button type="button" onclick={mark}>{tr(langue,'Fixer un point de départ','Set baseline')}</button>
    {#if baseline}<button type="button" onclick={clearBaseline}>{tr(langue,'Afficher la session','Show session')}</button>{/if}
    {#if snapshot}<button type="button" disabled={copyPending} onclick={copy}>{tr(langue,'Copier le diagnostic','Copy diagnostic')}</button>{/if}
  </div>
  {#if snapshot && metrics}
    <p role="status">{tr(langue,'Dernier relevé','Last snapshot')} · {interval ? tr(langue,'Depuis le point de départ','Since baseline') : tr(langue,'Session actuelle','Current session')} · {snapshot.paused ? tr(langue,'Suspendu','Paused') : tr(langue,'Disponible','Available')}</p>
    {#if baseline && !interval}<p role="status">{tr(langue,'Point de départ invalide : compteurs de session affichés.','Invalid baseline: showing session counters.')}</p>{/if}
    <dl class="metrics">
      <div><dt>{tr(langue,'Demandes','Requests')}</dt><dd>{number(metrics.requests)}</dd></div>
      <div><dt>{tr(langue,'Demandes mutualisées','Shared requests')}</dt><dd>{number(metrics.shared)}</dd></div>
      <div><dt>{tr(langue,'Lectures lancées','Reads dispatched')}</dt><dd>{number(metrics.dispatched)}</dd></div>
      <div><dt>{tr(langue,'Lectures réussies','Successful reads')}</dt><dd>{number(metrics.succeeded)}</dd></div>
      <div><dt>{tr(langue,'Lectures en erreur','Failed reads')}</dt><dd>{number(metrics.failed)}</dd></div>
      <div><dt>{tr(langue,'Demandes annulées','Cancelled requests')}</dt><dd>{number(metrics.cancelled)}</dd></div>
      <div><dt>{tr(langue,'Lectures abandonnées avant IPC','Reads abandoned before IPC')}</dt><dd>{number(metrics.abandoned)}</dd></div>
      <div><dt>{tr(langue,'Actives / en attente (instantané)','Active / queued (snapshot)')}</dt><dd>{number(snapshot.active)} / {number(snapshot.queued)}</dd></div>
      <div><dt>{tr(langue,'Attente moyenne avant IPC','Average wait before IPC')}</dt><dd>{average(metrics.queueWaitMs,metrics.dispatched)}</dd></div>
      <div><dt>{tr(langue,'Durée moyenne des lectures terminées','Average settled read duration')}</dt><dd>{average(metrics.readMs,metrics.succeeded+metrics.failed)}</dd></div>
    </dl>
    <p>{tr(langue,'L’attente inclut les pauses. Les lectures à cheval sur deux relevés sont comptées au départ ou à la fin selon le compteur. Une annulation consommateur ne met pas fin à un IPC déjà lancé.','Wait includes pauses. Reads crossing snapshots count at dispatch or settlement depending on the counter. Consumer cancellation does not stop an already dispatched IPC.')}</p>
    {#if copyStatus !== 'idle'}<p role="status">{copyStatus === 'ok' ? tr(langue,'Diagnostic copié.','Diagnostic copied.') : tr(langue,'Presse-papiers indisponible.','Clipboard unavailable.')}</p>{/if}
  {/if}
</section>
<style>
  .cover-diagnostic{display:grid;gap:10px;min-width:0;padding:12px;border:1px solid var(--border,#81899b);border-radius:11px;}
  .head{display:grid;gap:4px;}.head small,p,dt{font-size:.82rem;color:var(--muted);}p{margin:0;line-height:1.5;overflow-wrap:anywhere;}
  .actions{display:flex;flex-wrap:wrap;gap:8px;}.actions button{min-height:36px;border:1px solid var(--border,#81899b);border-radius:8px;padding:7px 10px;background:transparent;color:inherit;font:inherit;cursor:pointer;overflow-wrap:anywhere;max-width:100%;}.actions button:disabled{opacity:.55;cursor:default;}
  .metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,150px),1fr));gap:8px;margin:0;}.metrics div{min-width:0;display:grid;gap:4px;padding:9px;border:1px solid var(--border,#81899b);border-radius:8px;}dd{margin:0;font-size:1.15rem;font-weight:600;font-variant-numeric:tabular-nums;overflow-wrap:anywhere;}
  button:focus-visible{outline:2px solid var(--accent);outline-offset:3px;}@media(forced-colors:active){.cover-diagnostic,.metrics div{border-color:CanvasText;}.actions button{background:ButtonFace;color:ButtonText;border-color:ButtonText;}button:focus-visible{outline-color:Highlight;}}
</style>
