<script lang="ts">
  import { Monitor, ShieldCheck, Settings2, RefreshCw, Info } from "@lucide/svelte";
  import { onDestroy } from "svelte";
  import { api, type WindowsNotificationPolicy, type WindowsNotificationStatus } from "./api";
  import { tr, type LangueApp } from "./i18n";
  let { status, langue, revision = 0 }: { status: WindowsNotificationStatus | null; langue: LangueApp; revision?: number } = $props();
  let policy = $state<WindowsNotificationPolicy | "error" | null>(null);
  let busy = $state(false);
  let settingsError = $state(false);
  let settingsBusy = $state(false);
  let generation = 0;
  let disposed = false;
  const ready = $derived(status === "installed" || status === "portable-ready");
  function t(fr: string, en: string) { return tr(langue, fr, en); }
  async function refreshPolicy(identity: WindowsNotificationStatus | null) {
    const request = ++generation;
    policy = null;
    busy = false;
    if (identity !== "installed" && identity !== "portable-ready") return;
    busy = true;
    try {
      const result = await api.windowsNotificationPolicy();
      if (!disposed && request === generation) policy = result;
    } catch (e) {
      if (!disposed && request === generation) policy = "error";
      void api.logError(`Diagnostic notification Windows : ${String(e)}`).catch(() => {});
    } finally { if (!disposed && request === generation) busy = false; }
  }
  $effect(() => { void revision; void refreshPolicy(status); });
  // Returning from Settings should re-read Windows, not infer permission from identity.
  function refreshOnFocus() { if (!disposed && !busy && ready) void refreshPolicy(status); }
  onDestroy(() => { disposed = true; generation++; });
  async function openSettings() {
    if (disposed || settingsBusy) return;
    settingsBusy = true; settingsError = false;
    try { await api.windowsNotificationOpenSettings(); }
    catch (e) {
      if (!disposed) settingsError = true;
      void api.logError(`Paramètres notification Windows : ${String(e)}`).catch(() => {});
    } finally { if (!disposed) settingsBusy = false; }
  }
  function label(value: WindowsNotificationPolicy | "error" | null) {
    switch(value) {
      case "enabled": return t("Autorisées par Windows", "Allowed by Windows");
      case "blocked-app": return t("Bloquées pour GameDraw", "Blocked for GameDraw");
      case "blocked-user": return t("Bloquées pour le compte Windows", "Blocked for this Windows account");
      case "blocked-policy": return t("Bloquées par une stratégie système", "Blocked by system policy");
      case "blocked-manifest": return t("Identité non compatible avec les notifications", "Identity not toast capable");
      case "error": return t("Diagnostic indisponible", "Diagnostic unavailable");
      default: return t("Autorisation non déterminée", "Permission not determined");
    }
  }
</script>
<svelte:window onfocus={refreshOnFocus}/>
<div class="win-diagnostic" aria-busy={busy}>
  <div class="win-diagnostic-head">
    <span class="win-diagnostic-emblem" aria-hidden="true">{#if policy === "enabled"}<ShieldCheck size={23}/>{:else}<Monitor size={23}/>{/if}</span>
    <div><h4>{t("Autorisation système", "System permission")}</h4><p role="status">{busy ? t("Lecture de Windows…", "Reading Windows…") : ready ? label(policy) : t("Identité à vérifier d’abord", "Check the sender identity first")}</p></div>
    <button class="win-diag-refresh" type="button" onclick={()=>void refreshPolicy(status)} disabled={!ready || busy} aria-label={t("Relire l’autorisation Windows", "Refresh Windows permission")} title={t("Relire l’autorisation Windows", "Refresh Windows permission")}><RefreshCw size={17}/></button>
  </div>
  <p class="win-diag-hint"><Info size={15}/><span>{t("L’autorisation ne garantit pas l’affichage du bandeau : Ne pas déranger et les préférences Windows restent prioritaires.", "Permission does not guarantee a banner: Do not disturb and Windows preferences remain in control.")}</span></p>
  <button class="win-diag-settings" type="button" onclick={openSettings} disabled={settingsBusy || !status || status === "unsupported"}><Settings2 size={17}/>{t("Ouvrir les paramètres Windows", "Open Windows settings")}</button>
  {#if settingsError}<p class="win-diag-error" role="alert">{t("Ouverture impossible. Utilise Paramètres → Système → Notifications.", "Could not open settings. Use Settings → System → Notifications.")}</p>{/if}
</div>
<style>
 .win-diagnostic { display:grid; gap:10px; min-width:0; padding:13px; border:1px solid var(--border); border-radius:14px; background:var(--card); color:var(--studio-text,var(--text)); }
 .win-diagnostic-head { display:flex; align-items:center; gap:10px; min-width:0; }
 .win-diagnostic-emblem { display:grid; place-items:center; width:42px; height:42px; flex:none; border-radius:12px; color:var(--studio-ink,var(--accent)); border:1px solid var(--border); background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); }
 .win-diagnostic-head>div { flex:1; min-width:0; overflow-wrap:anywhere; }
 h4,p { margin:0; } h4 { font-size:.86rem; font-weight:750; } p { font-size:.77rem; line-height:1.45; color:var(--studio-muted,var(--muted)); }
 .win-diagnostic-head p { margin-top:4px; font-weight:650; color:var(--studio-ink,var(--accent)); }
 .win-diag-refresh,.win-diag-settings { display:flex; align-items:center; justify-content:center; gap:7px; color:var(--studio-ink,var(--accent)); background:var(--input); border:1px solid var(--border); border-radius:9px; font:inherit; font-size:.82rem; padding:8px 11px; cursor:pointer; min-width:0; overflow-wrap:anywhere; transition:border-color 150ms ease,transform 150ms ease; }
 .win-diag-refresh { flex:none; width:34px; height:34px; padding:0; }
 .win-diag-settings :global(svg),.win-diag-hint :global(svg) { flex:none; }
 .win-diag-hint { display:flex; align-items:flex-start; gap:7px; }
 button:hover:not(:disabled) { border-color:var(--studio-outline,var(--accent)); transform:translateY(-1px); } button:disabled { opacity:.6; cursor:not-allowed; } button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
 .win-diag-error { color:var(--studio-danger-ink,var(--danger)); }
 @media(prefers-reduced-motion:reduce) { button { transition:none; } button:hover:not(:disabled) { transform:none; } }
</style>
