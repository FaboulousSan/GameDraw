<script lang="ts">
  import { onDestroy } from 'svelte';
  import CoverReadDiagnostics from './CoverReadDiagnostics.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { Activity, Gauge, Cpu, MemoryStick, Monitor } from '@lucide/svelte';
  import { createPerformanceMonitor, type MonitorState, type NativeSample } from './performance-monitor';
  import { fxBudget, type FxPerformanceProfile } from './effects/engine';
  import { tr, type LangueApp } from './i18n';
  let { langue, profile }: { langue: LangueApp; profile: FxPerformanceProfile } = $props();
  let expanded = $state(false);
  let monitorState = $state<MonitorState>({ phase: 'idle' });
  let sampledProfile = $state<FxPerformanceProfile | null>(null);
  const budget = $derived(fxBudget(profile));
  const profileLabels = { classic: ['Classic 1.0.8', 'Classic 1.0.8'], eco: ['Éco','Eco'], balanced: ['Équilibré','Balanced'], premium: ['Premium','Premium'], ultra: ['Ultra','Ultra'] } as const;
  const profileLabel = $derived(tr(langue, profileLabels[profile][0], profileLabels[profile][1]));
  const result = $derived(monitorState.phase === 'done' ? monitorState.result : null);
  let controller: ReturnType<typeof createPerformanceMonitor> | null = null;
  function start() {
    if (!expanded || document.hidden) return;
    controller ??= createPerformanceMonitor({
      now: () => performance.now(), hidden: () => document.hidden,
      frame: cb => requestAnimationFrame(cb), cancelFrame: id => cancelAnimationFrame(id),
      delay: (cb, ms) => window.setTimeout(cb, ms), cancelDelay: id => clearTimeout(id),
      visibility: cb => { document.addEventListener('visibilitychange', cb); return () => document.removeEventListener('visibilitychange', cb); },
      native: () => invoke<NativeSample>('performance_snapshot'),
    }, next => { monitorState = next; });
    if (controller.start()) sampledProfile = profile;
  }
  function toggle() {
    expanded = !expanded;
    if (!expanded) { controller?.stop(); monitorState = { phase: 'idle' }; sampledProfile = null; }
  }
  // Never mix readings of different profiles. No timer or observer is created here.
  $effect(() => { if (sampledProfile !== null && sampledProfile !== profile) { controller?.stop(); monitorState = { phase: 'idle' }; sampledProfile = null; } });
  onDestroy(() => controller?.destroy());
  function num(v: number | null | undefined, digits = 1) { return v == null ? '—' : v.toLocaleString(langue, { maximumFractionDigits: digits, minimumFractionDigits: digits }); }
</script>
<section class="perf-studio" aria-label={tr(langue,'Diagnostic des performances','Performance diagnostic')}>
  <button type="button" class="perf-toggle" aria-expanded={expanded} aria-controls="gd-perf-body" onclick={toggle}>
    <span class="perf-emblem"><Activity size={21}/></span>
    <span class="perf-heading"><strong>Crystal Performance Monitor</strong><small>{tr(langue,'Diagnostic local à la demande','On-demand local diagnostic')}</small></span>
    <span class="perf-expand" aria-hidden="true">{expanded ? '−' : '+'}</span>
  </button>
  {#if expanded}
    <div id="gd-perf-body" class="perf-body">
      <p class="perf-hint">{tr(langue,'Mesure de 5 secondes, à lancer manuellement. Tu peux lancer un aperçu FX pendant le test. La mesure elle-même sollicite le moteur de rendu.','Start a five-second measurement manually. You can play an FX preview during the test. Measurement itself wakes the renderer.')}</p>
      <div class="perf-actions">
        <button type="button" class="perf-primary" disabled={monitorState.phase === 'running'} onclick={start}>{tr(langue,'Mesurer 5 s','Measure 5 s')}</button>
        <button type="button" class="perf-secondary" disabled={monitorState.phase !== 'running'} onclick={() => controller?.stop()}>{tr(langue,'Arrêter','Stop')}</button>
        <span class="perf-state" role="status">{monitorState.phase === 'running' ? tr(langue,'Mesure en cours…','Measuring…') : monitorState.phase === 'done' ? tr(langue,'Mesure terminée','Measurement complete') : monitorState.phase === 'cancelled' ? tr(langue,'Mesure annulée','Measurement cancelled') : tr(langue,'Au repos','Idle')}</span>
      </div>
      <div class="perf-grid">
        <div class="perf-metric"><Cpu size={18}/><span>CPU · {tr(langue,'processus Rust','Rust process')}</span><strong>{num(result?.native?.cpuPercent)}{result?.native?.cpuPercent != null ? ' %' : ''}</strong><small>{tr(langue,'Capacité CPU logique totale','Total logical CPU capacity')}</small></div>
        <div class="perf-metric"><MemoryStick size={18}/><span>RAM · {tr(langue,'processus Rust','Rust process')}</span><strong>{num(result?.native?.workingSetBytes == null ? null : result.native.workingSetBytes / 1048576)}{result?.native?.workingSetBytes != null ? ' MiB' : ''}</strong><small>Working set</small></div>
        <div class="perf-metric"><Gauge size={18}/><span>{tr(langue,'Cadence des callbacks RAF','RAF callback cadence')}</span><strong>{num(result?.render.callbacksPerSecond)}{result?.render.callbacksPerSecond != null ? ' Hz' : ''}</strong><small>{tr(langue,'Pas les FPS réellement présentés','Not actual presented FPS')}</small></div>
        <div class="perf-metric"><Monitor size={18}/><span>{tr(langue,'Intervalle RAF maximal','Longest RAF interval')}</span><strong>{num(result?.render.longestGapMs)}{result?.render.longestGapMs != null ? ' ms' : ''}</strong><small>{tr(langue,'Sur la fenêtre mesurée','During the sample')}</small></div>
      </div>
      <div class="perf-budget"><strong>{tr(langue,'Budget FX actif','Active FX budget')} · {profileLabel}</strong><span>{budget.fps} FPS max. · {budget.maxPixels.toLocaleString(langue)} px · DPR ≤ {budget.maxDpr}</span></div>
      <p class="perf-hint">{tr(langue,'GPU et processus WebView2 : non mesurés ici. Utilise le Gestionnaire des tâches ou le script Windows de qualification pour mesurer l’arbre de processus complet.','GPU and WebView2 processes: not measured here. Use Task Manager or the Windows qualification script to measure the full process tree.')}</p>
      <CoverReadDiagnostics {langue}/>
      {#if result}
        <p class="perf-hint">{tr(langue,'Durée observée','Observed duration')}: {num(result.render.elapsedMs / 1000, 2)} s · {result.render.callbacks} callbacks{result.native ? ` · PID ${result.native.pid}` : ''}. {#if !result.native}{tr(langue,'Compteurs natifs indisponibles.','Native counters unavailable.')}{/if}</p>
      {/if}
    </div>
  {/if}
</section>
<style>
  .perf-studio{min-width:0;max-width:100%;border:1px solid var(--border, #81899b);border-radius:14px;padding:12px;background:var(--gd-material-panel, var(--card));box-shadow:var(--gd-material-depth,none);overflow-wrap:anywhere;}
  .perf-toggle{display:flex;align-items:center;gap:12px;text-align:left;width:100%;min-width:0;padding:4px;background:transparent;color:inherit;border:0;cursor:pointer;}
  .perf-emblem{display:grid;place-items:center;flex:none;width:42px;height:42px;border-radius:12px;color:var(--accent);border:1px solid currentColor;background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 16%,transparent),transparent);}
  .perf-heading{display:grid;gap:3px;min-width:0;flex:1;}.perf-heading strong{font-size:1rem;}.perf-heading small,.perf-hint,.perf-metric small{font-size:.82rem;color:var(--muted);}
  .perf-expand{font-size:1.4rem;flex:none;}.perf-body{display:grid;gap:12px;padding-top:12px;min-width:0;}.perf-hint{margin:0;line-height:1.5;}
  .perf-actions{display:flex;align-items:center;flex-wrap:wrap;gap:8px;}.perf-actions button{min-width:0;max-width:100%;min-height:36px;border-radius:8px;padding:7px 12px;font:inherit;white-space:normal;overflow-wrap:anywhere;cursor:pointer;}
  .perf-primary{background:var(--accent);color:var(--on-accent);border:1px solid var(--accent);}.perf-secondary{background:transparent;color:inherit;border:1px solid var(--border,#81899b);}.perf-actions button:disabled{opacity:.55;cursor:default;}.perf-state{font-size:.82rem;}
  .perf-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,160px),1fr));gap:10px;min-width:0;}.perf-metric{display:grid;align-content:start;gap:6px;min-width:0;padding:12px;border:1px solid var(--border,#81899b);border-radius:11px;background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 8%,transparent),transparent);}.perf-metric :global(svg){color:var(--accent);}.perf-metric span{font-size:.84rem;}.perf-metric strong{font-size:clamp(1.2rem,2vw,1.65rem);font-variant-numeric:tabular-nums;}.perf-budget{display:flex;flex-wrap:wrap;justify-content:space-between;gap:6px;padding:10px;border:1px solid var(--border,#81899b);border-radius:8px;font-size:.84rem;}
  button:focus-visible{outline:2px solid var(--accent);outline-offset:3px;}@media(max-width:380px){.perf-studio{padding:9px;}.perf-actions button{flex:1 1 100%;}.perf-toggle{gap:7px;}.perf-emblem{width:34px;height:34px;}}
  @media(forced-colors:active){.perf-studio,.perf-metric,.perf-emblem,.perf-budget{background:Canvas;color:CanvasText;border:1px solid CanvasText;box-shadow:none;}.perf-actions button{background:ButtonFace;color:ButtonText;border:1px solid ButtonText;}.perf-actions button:disabled{opacity:1;color:GrayText;border:1px dashed GrayText;}button:focus-visible{outline-color:Highlight;}}
</style>
