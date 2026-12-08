<script lang="ts">
  import WindowsNotificationDiagnostics from "./WindowsNotificationDiagnostics.svelte";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { onMount } from "svelte";
  import { Bell, Loader2, RefreshCw } from "@lucide/svelte";
  import { api, type WindowsNotificationStatus } from "./api";
  import { tr, type LangueApp } from "./i18n";
  let { langue, confirmer }: { langue: LangueApp; confirmer: (message: string) => Promise<boolean> } = $props();
  let disposed = false;
  let notificationStatus = $state<WindowsNotificationStatus | null>(null);
  let notificationBusy = $state(false);
  let diagnosticRevision = $state(0);
  let notificationResult = $state<"sent" | "removed" | "error" | null>(null);
  async function refreshNotificationStatus() {
    if (disposed || notificationBusy) return;
    notificationBusy = true;
    notificationResult = null;
    try {
      const status = await api.windowsNotificationStatus();
      if (!disposed) { notificationStatus = status; diagnosticRevision++; }
    } catch (e) {
      if (!disposed) { notificationStatus = null; notificationResult = "error"; }
      void api.logError(`État notification Windows : ${String(e)}`).catch(() => {});
    } finally { if (!disposed) notificationBusy = false; }
  }
  onMount(() => {
    void refreshNotificationStatus();
    return () => { disposed = true; };
  });
  async function testerNotificationWindows() {
    if (disposed || notificationBusy || !notificationStatus || notificationStatus === "development" || notificationStatus === "unsupported") return;
    notificationBusy = true;
    notificationResult = null;
    const needsIdentity = notificationStatus === "portable-unregistered";
    try {
      if (needsIdentity) {
        const allowed = await confirmer(tr(langue,
          "Activer les notifications du portable ? Une identité GameDraw (Portable) sera enregistrée pour ton compte Windows (HKCU). Aucun droit administrateur ni lancement automatique. Tu peux la retirer depuis ces Options.",
          "Enable portable notifications? A GameDraw (Portable) identity will be registered for your Windows account (HKCU). No administrator privileges or automatic startup. You can remove it in these Options."));
        if (!allowed || disposed) return;
        const status = await api.windowsNotificationConfigure(true);
        if (disposed) return;
        notificationStatus = status;
      }
      if (disposed) return;
      if (notificationStatus !== "installed" && notificationStatus !== "portable-ready") throw new Error("Sender unavailable");
      await api.windowsNotificationSend("GameDraw", tr(langue, "Les notifications Windows de GameDraw sont prêtes à être testées.", "GameDraw Windows notification test."));
      if (!disposed) notificationResult = "sent";
    } catch (e) {
      if (!disposed) notificationResult = "error";
      void api.logError(`Test notification Windows : ${String(e)}`).catch(() => {});
    } finally { if (!disposed) { diagnosticRevision++; notificationBusy = false; } }
  }
  async function retirerIdentiteNotification() {
    if (disposed || notificationBusy || notificationStatus !== "portable-ready") return;
    notificationBusy = true;
    notificationResult = null;
    try {
      const allowed = await confirmer(tr(langue, "Retirer l’identité de notification du portable de ton compte Windows ? Les notifications intégrées restent disponibles.", "Remove the portable notification identity from your Windows account? In-app notifications remain available."));
      if (!allowed || disposed) return;
      const status = await api.windowsNotificationConfigure(false);
      if (!disposed) { notificationStatus = status; notificationResult = "removed"; }
    } catch (e) {
      if (!disposed) notificationResult = "error";
      void api.logError(`Identité notification Windows : ${String(e)}`).catch(() => {});
    } finally { if (!disposed) { diagnosticRevision++; notificationBusy = false; } }
  }
  function notificationStatusLabel(status: WindowsNotificationStatus | null) {
    switch (status) {
      case "installed": return tr(langue, "Édition installée", "Installed edition");
      case "portable-ready": return tr(langue, "Identité portable enregistrée", "Portable identity registered");
      case "portable-unregistered": return tr(langue, "Portable : activation nécessaire", "Portable: activation required");
      case "development": return tr(langue, "Disponible dans le build Windows distribué", "Available in the distributed Windows build");
      case "unsupported": return tr(langue, "Windows uniquement", "Windows only");
      default: return notificationResult === "error" ? tr(langue, "État indisponible", "Status unavailable") : tr(langue, "Vérification…", "Checking…");
    }
  }

</script>

<div class="gd-notification-card" aria-busy={notificationBusy}>
  <div class="gd-notification-head">
    <span class="gd-notification-icon" aria-hidden="true"><Bell size={22} strokeWidth={2}/></span>
    <div class="gd-notification-intro">
      <h3>{tr(langue, "Notifications Windows", "Windows notifications")}</h3>
      <p class="aide">{tr(langue, "Fin de session, succès et mises à jour, avec l’identité GameDraw.", "Session end, achievements and updates, with the GameDraw identity.")}</p>
    </div>
  </div>
  <div class="gd-notification-status" role="status" class:unavailable={!notificationStatus || notificationStatus === "portable-unregistered" || notificationStatus === "unsupported" || notificationStatus === "development"}>
    <span aria-hidden="true"></span><div class="gd-notification-status-copy">{notificationStatusLabel(notificationStatus)}</div>
    <button class="gd-notification-refresh" type="button" onclick={refreshNotificationStatus} disabled={notificationBusy} aria-label={tr(langue,"Actualiser l’état Windows","Refresh Windows status")} title={tr(langue,"Actualiser l’état Windows","Refresh Windows status")}><RefreshCw size={15}/></button>
  </div>
  {#if notificationStatus === "portable-unregistered"}
    <p class="aide">{tr(langue, "L’activation ajoute uniquement une identité de notification au registre de ton compte Windows. Elle ne modifie pas les préférences système.", "Activation only registers a notification identity for your Windows account. It does not change system preferences.")}</p>
  {/if}
  <WindowsNotificationDiagnostics status={notificationStatus} revision={diagnosticRevision} {langue}/>
  <div class="gd-notification-actions">
    <button type="button" class="gd-notification-primary gd-glossy-primary" onclick={testerNotificationWindows} disabled={notificationBusy || !notificationStatus || notificationStatus === "development" || notificationStatus === "unsupported"}>
      {#if notificationBusy}<Loader2 size={16}/>{:else}<Bell size={16}/>{/if}
      {notificationStatus === "portable-unregistered" ? tr(langue, "Activer et tester Windows", "Enable and test Windows") : tr(langue, "Tester Windows uniquement", "Test Windows only")}
    </button>
    {#if notificationStatus === "portable-ready"}
      <button type="button" class="gd-notification-secondary" onclick={retirerIdentiteNotification} disabled={notificationBusy}>{tr(langue, "Retirer l’identité portable", "Remove portable identity")}</button>
    {/if}
  </div>
  {#if notificationResult}
    <div class="gd-notification-result" class:failed={notificationResult === "error"} role="status">
      <svg class="gd-notification-result-icon" viewBox="0 0 48 48" aria-hidden="true" use:drawResultMotion={notificationResult === "sent"}>
        <circle cx="24" cy="24" r="21" fill="none" stroke="currentColor" stroke-opacity=".35" stroke-dasharray="2 4"/>
        <circle cx="24" cy="24" r="17" fill="none" stroke="currentColor" stroke-width="1.7" pathLength="1" stroke-dasharray="1" stroke-dashoffset="0" data-result-ring/>
        {#if notificationResult === "sent"}<path d="m15 24 6 6 12-13" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>
        {:else if notificationResult === "removed"}<path d="M16 24h16" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>
        {:else}<path d="M24 15v11m0 5v1" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>{/if}
      </svg>
      <div class="gd-notification-result-copy">
      <strong>{notificationResult === "sent" ? tr(langue,"Demande transmise","Request submitted") : notificationResult === "removed" ? tr(langue,"Identité retirée","Identity removed") : tr(langue,"Envoi ou lecture impossible","Send or read failed")}</strong>
      <p>
      {#if notificationResult === "sent"}{tr(langue, "Vérifie le bandeau ou le centre de notifications : l’affichage dépend de Windows.", "Check the banner or notification center: display depends on Windows.")}
      {:else if notificationResult === "removed"}{tr(langue, "Identité portable retirée. Les messages intégrés restent disponibles.", "Portable identity removed. In-app messages remain available.")}
      {:else}{tr(langue, "Notification indisponible. Consulte les paramètres Windows et le journal GameDraw. Les réglages des messages intégrés sont inchangés.", "Notification unavailable. Check Windows settings and the GameDraw log. In-app message preferences are unchanged.")}{/if}
      </p></div>
    </div>
  {/if}
  <p class="aide">{tr(langue, "Windows : Paramètres → Système → Notifications. Ne pas déranger et les règles système peuvent masquer les bandeaux.", "Windows: Settings → System → Notifications. Do not disturb and system rules may hide banners.")}</p>
</div>



<style>
  .gd-notification-card { display:flex; flex-direction:column; gap:12px; width:100%; min-width:0; padding:clamp(14px,2vw,20px); border-radius:var(--radius); border:1px solid color-mix(in srgb,var(--border) 70%,transparent); background:linear-gradient(160deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-text,var(--text)); box-shadow:inset 0 1px color-mix(in srgb,white 8%,transparent),0 8px 24px var(--studio-shadow,#00000029); overflow-wrap:anywhere; }
  .aide { color:var(--studio-muted,var(--muted)); font-size:.82rem; line-height:1.55; margin:0; }
  .gd-notification-actions button { display:flex; align-items:center; gap:8px; border-radius:var(--radius-sm); padding:9px 14px; cursor:pointer; font-family:var(--font-display); font-weight:700; font-size:.9rem; white-space:normal; overflow-wrap:anywhere; transition:transform 150ms ease,border-color 150ms ease; }
  .gd-notification-primary { background:var(--gd-glossy-background,var(--accent)); color:var(--on-accent); border:1px solid color-mix(in srgb,var(--accent) 80%,var(--border)); }
  .gd-notification-secondary { background:transparent; color:var(--studio-ink,var(--accent)); border:1px solid color-mix(in srgb,var(--accent) 50%,var(--border)); }
  .gd-notification-actions button:disabled { opacity:.58; cursor:not-allowed; }
  .gd-notification-actions button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .gd-notification-actions button:hover:not(:disabled) { transform:translateY(-1px); }
  @media(prefers-reduced-motion:reduce) { .gd-notification-actions button { transition:none; } .gd-notification-actions button:hover:not(:disabled) { transform:none; } }
  .gd-notification-head { display:flex; align-items:center; gap:12px; min-width:0; }
  .gd-notification-icon { display:grid; place-items:center; flex:0 0 46px; height:46px; border-radius:14px; color:var(--studio-ink,var(--accent)); background:color-mix(in srgb,var(--accent) 15%,var(--card)); border:1px solid color-mix(in srgb,var(--accent) 30%,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent); }
  .gd-notification-intro { min-width:0; }
  .gd-notification-intro h3 { font-family:var(--font-display); font-size:1.13rem; margin:0 0 3px; color:var(--studio-text,var(--text)); }
  .gd-notification-intro p { margin:0; }
  .gd-notification-status { display:flex; align-items:center; gap:8px; padding:9px 11px; border-radius:10px; background:var(--input); color:var(--studio-text,var(--text)); border:1px solid var(--border); font-size:.82rem; font-weight:650; overflow-wrap:anywhere; }
  .gd-notification-status span { flex:0 0 7px; height:7px; border-radius:50%; background:var(--studio-ink,var(--accent)); }
  .gd-notification-status.unavailable span { background:var(--studio-muted,var(--muted)); }
  .gd-notification-status-copy { flex:1; min-width:0; }
  .gd-notification-refresh { display:grid; place-items:center; flex:0 0 32px; height:32px; border:1px solid var(--border); border-radius:8px; background:var(--card); color:var(--studio-ink,var(--accent)); cursor:pointer; }
  .gd-notification-refresh:hover:not(:disabled) { border-color:var(--studio-outline,var(--accent)); }
  .gd-notification-refresh:disabled { opacity:.6; cursor:wait; }
  .gd-notification-refresh:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:2px; }
  .gd-notification-actions { display:flex; flex-wrap:wrap; gap:8px; }
  .gd-notification-actions button { min-width:0; min-height:40px; flex:1 1 190px; justify-content:center; }
  .gd-notification-actions :global(svg) { flex:none; }
  .gd-notification-result { margin:0; padding:10px 12px; border-radius:10px; color:var(--studio-text,var(--text)); background:color-mix(in srgb,var(--accent) 8%,var(--card)); border:1px solid color-mix(in srgb,var(--accent) 30%,var(--border)); font-size:.82rem; line-height:1.5; }
  .gd-notification-result { display:flex; align-items:center; gap:12px; min-width:0; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); }
  .gd-notification-result-icon { width:42px; height:42px; flex:none; color:var(--studio-ink,var(--accent)); }
  .gd-notification-result-copy { min-width:0; overflow-wrap:anywhere; }
  .gd-notification-result-copy strong { display:block; font-size:.86rem; margin-bottom:3px; }
  .gd-notification-result-copy p { margin:0; }
  .gd-notification-result.failed .gd-notification-result-icon { color:var(--studio-danger-ink,var(--danger)); }

  .gd-notification-result.failed { color:var(--studio-danger-ink,var(--danger)); border-color:color-mix(in srgb,var(--danger) 45%,var(--border)); background:var(--card); }

  @media(forced-colors:active) { .gd-notification-result, .gd-notification-result.failed { border:1px solid CanvasText; background:Canvas; color:CanvasText; } .gd-notification-result-icon, .gd-notification-result.failed .gd-notification-result-icon { color:CanvasText; } }
</style>
