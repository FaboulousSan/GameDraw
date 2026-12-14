<script lang="ts">
  import { Bell, EyeOff, Monitor, LayoutGrid, Layers3, Check, Timer, Trophy, RefreshCw, SlidersHorizontal, Play } from "@lucide/svelte";
  import { noticeModeMotion } from "./theme-motion.mjs";
  import type { AppConfig } from "./types";
  import type { SettingsSaveStatus } from "./settings-save";
  import { notificationChannels, setNoticeChannel, setNoticeMode, noticeMode, noticeChannelCounts, type NoticeEvent, type NoticeChannel, type NoticeMode } from "./notification-preferences";
  import { tr } from "./i18n";
  import WindowsNotificationsCard from "./WindowsNotificationsCard.svelte";
  let { config, onConfigChange, confirmer, onPreview, saveStatus }: { config: AppConfig; onConfigChange: (cfg: AppConfig) => void | Promise<void>; confirmer: (message: string) => Promise<boolean>; onPreview: (message: string) => void; saveStatus?: SettingsSaveStatus } = $props();
  let saving = $state(false);
  let saveFailed = $state(false);
  $effect(() => { if (saveStatus === "saved") saveFailed = false; });
  const mode = $derived(noticeMode(config));
  const counts = $derived(noticeChannelCounts(config));
  const modes = [
    { id: "both", icon: Layers3, fr: "Les deux", en: "Both", descFr: "GameDraw + Windows", descEn: "GameDraw + Windows" },
    { id: "internal", icon: LayoutGrid, fr: "GameDraw", en: "GameDraw", descFr: "Dans l’application", descEn: "Inside the app" },
    { id: "windows", icon: Monitor, fr: "Windows", en: "Windows", descFr: "Centre de notifications", descEn: "Notification center" },
    { id: "silent", icon: EyeOff, fr: "Silencieux", en: "Silent", descFr: "Aucune alerte facultative", descEn: "No optional alerts" },
  ] as const;
  const events = [
    { id: "session", icon: Timer, fr: "Fin de session", en: "Session finished", descFr: "Lorsque le chrono atteint zéro", descEn: "When the timer reaches zero" },
    { id: "succes", icon: Trophy, fr: "Succès", en: "Achievements", descFr: "Un nouveau succès débloqué", descEn: "A new achievement unlocked" },
    { id: "update", icon: RefreshCw, fr: "Mises à jour", en: "Updates", descFr: "Nouvelle version détectée", descEn: "New version detected" },
  ] as const;
  const channels = [{id:"internal", fr:"GameDraw", en:"GameDraw"}, {id:"windows", fr:"Windows", en:"Windows"}] as const;
  function t(fr: string, en: string) { return tr(config.langue, fr, en); }
  async function persist(next: AppConfig) {
    if (saving) return;
    saving = true; saveFailed = false;
    try { await onConfigChange(next); }
    catch { if (saveStatus !== "saved") saveFailed = true; }
    finally { saving = false; }
  }
  function choose(mode: Exclude<NoticeMode,"custom">) { void persist(setNoticeMode(config, mode)); }
  function toggle(event: NoticeEvent, channel: NoticeChannel) { void persist(setNoticeChannel(config, event, channel, !notificationChannels(config,event)[channel])); }
</script>

<section class="notice-studio" aria-label={t("Centre de notifications", "Notification center")}>
  <header class="notice-hero">
    <div class="notice-emblem"><Bell size={27} strokeWidth={1.8}/></div>
    <div class="notice-hero-copy"><span class="notice-eyebrow">GameDraw · {t("Préférences", "Preferences")}</span><h2>{t("Centre de notifications", "Notification center")}</h2><p>{t("Choisis où et quand GameDraw t’informe.", "Choose where and when GameDraw notifies you.")}</p></div>
    <span class="notice-mode"><SlidersHorizontal size={14}/>{mode === "custom" ? t("Personnalisé", "Custom") : t(modes.find(m=>m.id===mode)?.fr ?? "",modes.find(m=>m.id===mode)?.en ?? "")}</span>
  </header>
  <div class="notice-panel" aria-busy={saving}>
    <div class="notice-workbench">
    <div class="notice-quick">
    <h3>{t("Modes rapides", "Quick modes")}</h3>
    <p>{t("Un clic pour régler les trois événements. Affine ensuite chaque canal indépendamment.", "Set all three events in one click. Fine-tune each channel independently below.")}</p>
    <div class="notice-modes" use:noticeModeMotion role="group" aria-label={t("Modes de notification", "Notification modes")}>
      {#each modes as item (item.id)}
        <button type="button" class="notice-mode-card" class:chosen={mode===item.id} aria-pressed={mode===item.id} disabled={saving} onclick={()=>choose(item.id)}>
          <span class="notice-edge" aria-hidden="true"><span data-notice-sheen></span></span>
          <span class="notice-mode-icon"><item.icon size={20} strokeWidth={1.9}/></span>
          <span class="notice-mode-title">{t(item.fr,item.en)}</span><span class="notice-mode-desc">{t(item.descFr,item.descEn)}</span>
          {#if mode===item.id}<span class="notice-check"><Check size={14} strokeWidth={2.6}/></span>{/if}
        </button>
      {/each}
    </div>
    <div class="notice-route" aria-hidden="true">
      <span class="notice-route-origin"><Bell size={20}/></span>
      <svg viewBox="0 0 120 46" preserveAspectRatio="none" class="notice-route-svg" fill="none"><path class:route-active={counts.internal > 0} d="M1 23H32Q48 23 48 10H119"/><path class:route-active={counts.windows > 0} d="M1 23H32Q48 23 48 36H119"/></svg>
      <div class="notice-route-dest"><span class:route-enabled={counts.internal > 0}><LayoutGrid size={14}/> GameDraw</span><span class:route-enabled={counts.windows > 0}><Monitor size={14}/> Windows</span></div>
    </div>
    </div>
    <div class="notice-custom">
    <div class="notice-section-head"><h3>{t("Personnaliser les alertes", "Customize alerts")}</h3><span>{t("6 réglages indépendants", "6 independent settings")}</span></div>
    <div class="notice-matrix">
      <div class="notice-matrix-head" aria-hidden="true"><span>{t("Événement", "Event")}</span><span>GameDraw</span><span>Windows</span></div>
      {#each events as event (event.id)}
        <div class="notice-row">
          <div class="notice-event"><span class="notice-event-icon"><event.icon size={18}/></span><div><strong>{t(event.fr,event.en)}</strong><small>{t(event.descFr,event.descEn)}</small></div></div>
          {#each channels as channel (channel.id)}
            {@const enabled=notificationChannels(config,event.id)[channel.id]}
            <button type="button" role="switch" aria-checked={enabled} aria-label={`${t(event.fr,event.en)} · ${t(channel.fr,channel.en)}`} class="notice-switch" class:enabled disabled={saving} onclick={()=>toggle(event.id,channel.id)}>
              <span class="notice-track gd-switch-track" aria-hidden="true"><span class="gd-switch-thumb"></span></span><span class="notice-switch-label">{enabled?t("Oui","On"):t("Non","Off")}</span>
            </button>
          {/each}
        </div>
      {/each}
    </div>
    <div class="notice-summary" aria-label={t("Canaux configurés", "Configured channels")}>
      {#each channels as channel (channel.id)}
        <div class="notice-summary-item">
          <div class="notice-summary-label"><span>{#if channel.id === "internal"}<LayoutGrid size={15}/>{:else}<Monitor size={15}/>{/if}{t(channel.fr,channel.en)}</span><strong>{counts[channel.id]}/3</strong></div>
          <div class="notice-summary-track" aria-hidden="true">{#each [0,1,2] as segment}<span class:filled={segment < counts[channel.id]}></span>{/each}</div>
          <small>{t("Événements configurés", "Configured events")}</small>
        </div>
      {/each}
    </div>
    </div>
    </div>
    <p class="notice-footnote">{t("Les alertes de sécurité et confirmations restent visibles. Les effets et sons de fin de session et de succès suivent le canal GameDraw ; les sons de tirage gardent leur réglage. La recherche de mises à jour reste indépendante.", "Safety alerts and confirmations stay visible. Session and achievement effects and sounds follow the GameDraw channel; draw sounds keep their setting. Update checks remain independent.")}</p>
    {#if saving}<p role="status">{t("Enregistrement…", "Saving…")}</p>{/if}
    {#if saveFailed}<p class="notice-error" role="alert">{t("Enregistrement non confirmé. Réessaie avant de fermer GameDraw.", "Save not confirmed. Retry before closing GameDraw.")} <button type="button" class="notice-preview-button" onclick={()=>void persist(config)}>{t("Réessayer", "Retry")}</button></p>{/if}
  </div>
  <div class="notice-panel notice-preview">
    <div class="notice-preview-copy"><span class="notice-mode-icon"><LayoutGrid size={21}/></span><div><h3>{t("Aperçu GameDraw", "GameDraw preview")}</h3><p>{t("Teste le style intégré, même si les alertes automatiques sont désactivées.", "Preview the in-app style even if automatic alerts are off.")}</p></div></div>
    <button class="notice-preview-button gd-glossy-primary" type="button" onclick={()=>onPreview(t("Voilà à quoi ressemble une notification GameDraw !", "This is how a GameDraw notification looks!"))}><Play size={16}/>{t("Tester GameDraw", "Test GameDraw")}</button>
  </div>
  <WindowsNotificationsCard langue={config.langue} {confirmer}/>
</section>

<style>
  .notice-studio { display:grid; gap:14px; min-width:0; color:var(--studio-text,var(--text)); }
  .notice-hero,.notice-panel { box-sizing:border-box; min-width:0; padding:clamp(12px,2vw,22px); border:1px solid var(--border); border-radius:18px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent),0 8px 26px var(--studio-shadow,#00000020); }
  .notice-hero { position:relative; isolation:isolate; overflow:hidden; display:flex; flex-wrap:wrap; align-items:center; gap:14px; }
  .notice-hero::before { content:""; position:absolute; inset:0; z-index:-1; pointer-events:none; background:radial-gradient(ellipse at 0% 0%,color-mix(in srgb,var(--accent) 23%,transparent),transparent 65%); animation:notice-entrance 560ms ease-out 1; }
  .notice-emblem { display:grid; place-items:center; flex:0 0 54px; height:54px; border-radius:17px; color:var(--studio-ink,var(--accent)); background:color-mix(in srgb,var(--accent) 16%,var(--card)); border:1px solid color-mix(in srgb,var(--accent) 40%,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); animation:notice-emblem 360ms cubic-bezier(.2,.8,.2,1) 1; }
  .notice-hero-copy { flex:1 1 155px; min-width:0; }
  .notice-eyebrow { color:var(--studio-ink,var(--accent)); font-size:.72rem; font-weight:750; letter-spacing:.06em; text-transform:uppercase; }
  h2,h3,p { margin:0; overflow-wrap:anywhere; } h2,h3 { font-family:var(--font-display); } h2 { font-size:clamp(1.05rem,2.4vw,1.55rem); line-height:1.2; margin:4px 0 5px; } h3 { font-size:1rem; }
  p,small,.notice-mode-desc,.notice-section-head>span { color:var(--studio-muted,var(--muted)); font-size:.81rem; line-height:1.45; }
  .notice-mode { display:flex; align-items:center; gap:6px; border:1px solid var(--border); border-radius:20px; padding:6px 10px; font-size:.75rem; font-weight:700; color:var(--studio-ink,var(--accent)); }
  .notice-panel { display:grid; gap:11px; }
  .notice-route { display:grid; grid-template-columns:40px minmax(0,1fr) minmax(0,110px); align-items:center; gap:5px; padding:10px; border:1px solid var(--border); border-radius:13px; background:var(--card); }
  .notice-route-origin { display:grid; place-items:center; width:40px; height:40px; border-radius:12px; border:1px solid var(--border); color:var(--studio-ink,var(--accent)); background:var(--input); }
  .notice-route-svg { width:100%; height:46px; overflow:visible; }
  .notice-route-svg path { stroke:var(--border); stroke-width:2; stroke-dasharray:3 3; vector-effect:non-scaling-stroke; transition:stroke 180ms ease; }
  .notice-route-svg path.route-active { stroke:var(--studio-ink,var(--accent)); stroke-dasharray:none; }
  .notice-route-dest { display:grid; gap:5px; min-width:0; }
  .notice-route-dest span { display:flex; align-items:center; gap:5px; padding:4px 6px; border:1px solid var(--border); border-radius:7px; color:var(--studio-muted,var(--muted)); font-size:.73rem; font-weight:650; overflow-wrap:anywhere; }
  .notice-route-dest span.route-enabled { color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .notice-edge { position:absolute; inset:0 10px auto; height:2px; overflow:hidden; border-radius:2px; pointer-events:none; }
  .notice-edge span { display:block; height:100%; width:100%; opacity:0; background:linear-gradient(90deg,transparent,var(--studio-ink,var(--accent)),transparent); }
  @media(prefers-reduced-motion:reduce) { .notice-route-svg path { transition:none; } }
  @media(forced-colors:active) { .notice-edge { display:none; } .notice-route-svg path.route-active { stroke:Highlight; } .notice-route-svg path { stroke:GrayText; } }
  .notice-modes { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:8px; }
  @media(min-width:950px) { .notice-modes { grid-template-columns:repeat(4,minmax(0,1fr)); } }
  .notice-mode-card { position:relative; min-width:0; text-align:left; display:grid; align-content:start; gap:5px; padding:12px; border:1px solid var(--border); border-radius:13px; background:var(--card); color:var(--studio-text,var(--text)); cursor:pointer; font:inherit; transition:transform 150ms ease,border-color 150ms ease,background 150ms ease; overflow-wrap:anywhere; }
  .notice-mode-card.chosen { border-color:var(--studio-outline,var(--accent)); background:color-mix(in srgb,var(--accent) 9%,var(--card)); box-shadow:inset 0 0 0 1px var(--studio-outline,var(--accent)); }
  .notice-mode-icon,.notice-event-icon { display:grid; place-items:center; border-radius:10px; width:34px; height:34px; color:var(--studio-ink,var(--accent)); background:color-mix(in srgb,var(--accent) 12%,var(--card)); flex:none; }
  .notice-mode-title { font-weight:750; font-size:.88rem; }
  .notice-check { position:absolute; top:10px; right:10px; display:grid; place-items:center; width:22px; height:22px; border-radius:50%; background:var(--accent); color:var(--on-accent); animation:notice-emblem 220ms ease-out 1; }
  .notice-section-head { display:flex; flex-wrap:wrap; justify-content:space-between; align-items:baseline; gap:5px; margin-top:5px; }
  .notice-matrix { border:1px solid var(--border); border-radius:13px; overflow:hidden; background:var(--card); }
  .notice-matrix-head,.notice-row { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,90px) minmax(0,90px); align-items:center; gap:8px; padding:10px; }
  .notice-matrix-head { font-size:.73rem; font-weight:700; color:var(--studio-muted,var(--muted)); background:var(--input); }
  .notice-matrix-head span:not(:first-child) { text-align:center; }
  .notice-row { border-top:1px solid var(--border); }
  .notice-summary { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:8px; }
  .notice-summary-item { display:grid; gap:7px; min-width:0; padding:12px; border:1px solid var(--border); border-radius:13px; background:var(--card); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 9%,transparent); }
  .notice-summary-label { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:4px; font-size:.8rem; font-weight:700; color:var(--studio-text,var(--text)); }
  .notice-summary-label>span { display:flex; flex-wrap:wrap; align-items:center; gap:5px; min-width:0; overflow-wrap:anywhere; }
  .notice-summary-label strong { color:var(--studio-ink,var(--accent)); font-variant-numeric:tabular-nums; }
  .notice-summary-track { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:4px; }
  .notice-summary-track span { height:6px; border-radius:4px; background:var(--input); border:1px solid var(--border); transition:background 160ms ease,border-color 160ms ease; }
  .notice-summary-track span.filled { background:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .notice-switch:hover:not(:disabled) { background:color-mix(in srgb,var(--accent) 8%,transparent); }
  .notice-event { display:flex; gap:9px; align-items:center; min-width:0; }
  .notice-event div { min-width:0; display:grid; gap:3px; overflow-wrap:anywhere; }
  .notice-event strong { font-size:.86rem; } .notice-event small { font-size:.74rem; }
  .notice-switch { display:grid; justify-items:center; gap:4px; background:transparent; color:var(--studio-text,var(--text)); border:0; border-radius:9px; padding:5px 0; cursor:pointer; min-width:0; font:inherit; }
  .notice-track { flex:none; }
  .notice-studio .notice-switch:disabled { opacity:1; }
  @media(forced-colors:active) { .notice-summary-track span { forced-color-adjust:none; background:Canvas; border-color:CanvasText; transition:none; } .notice-summary-track span.filled { background:Highlight; border-color:Highlight; } }
  .notice-switch-label { font-size:.72rem; font-weight:650; }
  .notice-preview { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; }
  .notice-preview-copy { display:flex; align-items:center; gap:10px; flex:1 1 180px; min-width:0; } .notice-preview-copy div { min-width:0; }
  .notice-preview-button { display:flex; align-items:center; justify-content:center; gap:8px; border:1px solid var(--accent); border-radius:10px; padding:10px 12px; background:var(--accent); color:var(--on-accent); font:inherit; font-size:.86rem; font-weight:700; cursor:pointer; max-width:100%; overflow-wrap:anywhere; }
  .notice-studio button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; } .notice-studio button:disabled { opacity:.65; cursor:wait; }
  .notice-mode-card:hover:not(:disabled) { transform:translateY(-2px); border-color:var(--studio-outline,var(--accent)); }
  .notice-error { color:var(--studio-danger-ink,var(--danger)); }
  @keyframes notice-entrance { from {opacity:0; transform:translateX(-12px)} to {opacity:1; transform:none} } @keyframes notice-emblem { from {opacity:.55;transform:scale(.88)} to {opacity:1;transform:none} }
  @media(max-width:520px) { .notice-matrix-head,.notice-row { grid-template-columns:minmax(0,1fr) minmax(0,62px) minmax(0,62px); gap:4px; padding:8px 6px; } .notice-event-icon { display:none; } .notice-mode-card { padding:9px; } .notice-mode-desc { font-size:.74rem; } }
  @media(prefers-reduced-motion:reduce) { .notice-hero::before,.notice-emblem,.notice-check { animation:none; } .notice-mode-card,.notice-summary-track span { transition:none; } .notice-mode-card:hover:not(:disabled) { transform:none; } }
  /* B13 — keep settings together on compact windows and use actual panel width. */
  .notice-studio { container-type:inline-size; }
  .notice-workbench,.notice-quick,.notice-custom { display:grid; gap:11px; min-width:0; align-content:start; }
  .notice-custom { border-top:1px solid var(--border); padding-top:12px; }
  .notice-custom .notice-section-head { margin-top:0; }
  .notice-mode-card { min-height:94px; }
  .notice-mode-icon { border:1px solid color-mix(in srgb,var(--accent) 25%,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .notice-mode-card.chosen .notice-mode-icon { background:color-mix(in srgb,var(--accent) 20%,var(--card)); }
  .notice-quick .notice-modes { grid-template-columns:repeat(2,minmax(0,1fr)); }
  .notice-switch { min-height:44px; }
  @container (min-width:880px) {
    .notice-workbench { grid-template-columns:minmax(0,1fr) minmax(0,1.08fr); gap:clamp(16px,2vw,28px); align-items:start; }
    .notice-custom { border-top:0; padding-top:0; border-inline-start:1px solid var(--border); padding-inline-start:clamp(16px,2vw,28px); }
  }
  @container (max-width:350px) {
    .notice-quick .notice-modes { grid-template-columns:minmax(0,1fr); }
    .notice-mode-card { min-height:0; grid-template-columns:34px minmax(0,1fr); align-items:center; padding-inline-end:34px; }
    .notice-mode-card .notice-mode-icon { grid-row:1/3; }
    .notice-mode-card .notice-mode-title,.notice-mode-card .notice-mode-desc { grid-column:2; }
    .notice-matrix-head,.notice-row { grid-template-columns:minmax(0,1fr) minmax(0,54px) minmax(0,54px); gap:4px; padding:8px 5px; }
    .notice-event-icon { display:none; }
    .notice-route { grid-template-columns:32px minmax(0,1fr) minmax(0,92px); padding:7px; }
    .notice-route-origin { width:32px; height:32px; }
  }
  @media(forced-colors:active) {
    .notice-custom,.notice-mode-icon { border-color:CanvasText; box-shadow:none; }
    .notice-mode-card.chosen { outline:2px solid Highlight; outline-offset:-3px; }
  }
</style>
