<script lang="ts">
  import { motionDuration } from "./ui-motion";
  import { Sparkles, Download, ArrowRight, X, GitBranch, ShieldCheck } from "@lucide/svelte";
  import { fly, fade } from "svelte/transition";
  import type { GithubRelease } from "./api";
  import { tr, type LangueApp } from "./i18n";

  let { release, currentVersion, langue, onDetails, onDismiss, preview = false }: {
    release: GithubRelease;
    currentVersion: string;
    langue: LangueApp;
    onDetails: () => void;
    onDismiss: () => void;
    preview?: boolean;
  } = $props();
  const maxPreview = 160;
</script>

<aside class="gd-update-pop" in:fly={{ y: -10, duration: motionDuration(240) }} out:fade={{ duration: motionDuration(180) }} aria-labelledby="gd-update-title" role="status">
  <div class="gd-update-glow" aria-hidden="true"></div>
  <div class="gd-update-header">
    <span class="gd-update-emblem gd-emblem" aria-hidden="true"><Sparkles size={21}/></span>
    <span class="gd-update-label">{preview ? tr(langue,"APERÇU DE LA NOTIFICATION","NOTIFICATION PREVIEW") : tr(langue, "MISE À JOUR DISPONIBLE", "UPDATE AVAILABLE")}</span>
    <button class="gd-update-close" type="button" aria-label={tr(langue, "Plus tard", "Later")} onclick={onDismiss}><X size={17}/></button>
  </div>
  <h2 id="gd-update-title">GameDraw <span>v{release.version}</span></h2>
  <div class="gd-update-versions" aria-label={tr(langue,"Versions actuelle et disponible", "Current and available versions")}>
    <span>v{currentVersion}</span><ArrowRight size={17}/><strong>v{release.version}</strong>
    <small><GitBranch size={13}/>{release.tag}</small>
  </div>
  {#if release.notes.trim()}
    <p class="gd-update-notes">{release.notes.trim().slice(0,maxPreview)}{release.notes.trim().length > maxPreview ? "…" : ""}</p>
  {:else}
    <p class="gd-update-notes">{tr(langue,"Une nouvelle version vient d'être publiée sur le GitHub officiel.","A new version has been published on the official GitHub repository.")}</p>
  {/if}
  <div class="gd-update-actions">
    <button type="button" class="gd-update-primary gd-glossy-primary" onclick={preview ? onDismiss : onDetails}><Download size={17}/>{preview ? tr(langue,"Fermer l'aperçu","Close preview") : tr(langue,"Voir et télécharger","View and download")}</button>
    <button type="button" class="gd-update-later" onclick={onDismiss}>{tr(langue,"Plus tard","Later")}</button>
  </div>
  <div class="gd-update-safe"><ShieldCheck size={14}/>{preview ? tr(langue,"Démonstration : aucune release réelle","Preview only: no actual release") : tr(langue,"Aucun téléchargement sans ton accord","No download without your permission")}</div>
</aside>

<style>
  .gd-update-pop { position:fixed; z-index:1300; right:var(--update-edge); top:var(--update-top); --update-edge:19px; --update-top:78px; width:min(390px,calc(100vw - 2 * var(--update-edge))); max-height:calc(100dvh - var(--update-top) - 12px); box-sizing:border-box; overflow-x:hidden; overflow-y:auto; overscroll-behavior:contain; padding:19px 19px 15px; border-radius:19px;
    background:linear-gradient(150deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); color:var(--studio-text,var(--text));
    border:1px solid color-mix(in srgb,var(--accent) 45%,transparent);
    box-shadow:0 22px 65px rgba(0,0,0,.32),0 0 24px color-mix(in srgb,var(--accent) 15%,transparent);
    isolation:isolate; }
  .gd-update-glow { position:absolute; width:110px; height:85px; right:0; top:0; transform-origin:top right; background:radial-gradient(ellipse at top right,color-mix(in srgb,var(--accent) 32%,transparent),transparent 72%); opacity:.23; pointer-events:none; animation:gd-pulse 560ms ease-out 1; z-index:-1; }
  .gd-update-header { display:flex; gap:10px; align-items:center; }
  .gd-update-pop::before { content:""; position:absolute; top:0; left:12%; right:12%; height:1px; background:linear-gradient(90deg,transparent,var(--studio-ink,var(--accent)),transparent); opacity:.55; pointer-events:none; }
  .gd-update-emblem { display:grid; place-items:center; color:var(--studio-ink,var(--accent)); width:38px; height:38px; flex:none; border-radius:12px; border:1px solid color-mix(in srgb,var(--accent) 28%,var(--border)); background:linear-gradient(145deg,color-mix(in srgb,var(--accent) 23%,var(--card)),color-mix(in srgb,var(--accent) 8%,var(--card))); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 10%,transparent); animation:gd-float 420ms ease-out 1; }
  .gd-update-label { flex:1; min-width:0; overflow-wrap:anywhere; font-weight:750; font-size:.73rem; letter-spacing:.075em; color:var(--studio-ink,var(--accent)); }
  .gd-update-close { display:grid; place-items:center; border:0; width:28px; height:28px; flex:none; border-radius:8px; background:transparent; color:var(--studio-muted,var(--muted)); cursor:pointer; }
  .gd-update-close:hover { background:color-mix(in srgb,var(--text) 9%,transparent); color:var(--text); }
  h2 { font-family:var(--font-display); font-weight:800; font-size:1.55rem; margin:13px 0 8px; line-height:1.15; overflow-wrap:anywhere; }
  h2 span { color:var(--studio-ink,var(--accent)); }
  .gd-update-versions { display:flex; flex-wrap:wrap; align-items:center; gap:9px; font-size:.88rem; border:1px solid color-mix(in srgb,var(--border) 80%,transparent); border-radius:11px; padding:9px 10px; background:color-mix(in srgb,var(--input) 70%,transparent); }
  .gd-update-versions > span { color:var(--studio-muted,var(--muted)); overflow-wrap:anywhere; min-width:0; }
  .gd-update-versions strong { color:var(--studio-ink,var(--accent)); font-weight:800; min-width:0; overflow-wrap:anywhere; }
  .gd-update-versions small { display:inline-flex; gap:4px; align-items:center; margin-left:auto; color:var(--studio-muted,var(--muted)); font-size:.72rem; min-width:0; overflow-wrap:anywhere; }
  .gd-update-notes { margin:12px 0 15px; color:var(--studio-muted,var(--muted)); font-size:.86rem; line-height:1.5; white-space:pre-line; overflow-wrap:anywhere; max-height:90px; overflow:hidden; }
  .gd-update-actions { display:flex; gap:8px; flex-wrap:wrap; }
  .gd-update-actions button { cursor:pointer; transition:transform var(--ui-fast) var(--ui-ease),filter var(--ui-fast) ease; padding:10px 12px; border-radius:10px; font-weight:750; font-size:.82rem; min-width:0; max-width:100%; overflow-wrap:anywhere; }
  .gd-update-primary { border:1px solid color-mix(in srgb,var(--accent) 70%,transparent); background:var(--gd-glossy-background,var(--accent)); color:var(--on-accent); display:inline-flex; align-items:center; justify-content:center; gap:8px; flex:1 1 190px; }
  @media (hover:hover) and (pointer:fine) and (prefers-reduced-motion:no-preference) { .gd-update-primary:hover { transform:translateY(-1px); } }
  .gd-update-later { border:1px solid color-mix(in srgb,var(--text) 14%,transparent); background:transparent; color:var(--studio-muted,var(--muted)); flex:1 1 85px; }
  .gd-update-safe { display:flex; gap:5px; align-items:flex-start; color:var(--studio-muted,var(--muted)); margin-top:12px; font-size:.72rem; line-height:1.4; overflow-wrap:anywhere; }
  @keyframes gd-float { 0%,100%{transform:translateY(0)}50%{transform:translateY(-3px)} }
  .gd-update-header :global(svg), .gd-update-versions :global(svg), .gd-update-actions :global(svg), .gd-update-safe :global(svg) { flex:none; }
  .gd-update-pop button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:-2px; }
  .gd-update-primary:focus-visible { outline-color:var(--on-accent); }
  @media (max-width:520px){ .gd-update-pop{--update-edge:10px; --update-top:58px; padding:14px;} }
  @media (max-height:360px){ .gd-update-pop{--update-top:12px;} }
  @media (prefers-reduced-motion:reduce) { .gd-update-glow,.gd-update-emblem {animation:none;} .gd-update-primary:hover{transform:none;} }

  /* T8M: preserve consent and existing short entrance; no moving backdrop. */
  .gd-update-pop { border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 5px 12px var(--studio-shadow,rgba(0,0,0,.2)),0 18px 38px var(--studio-shadow,rgba(0,0,0,.2)); }
  .gd-update-glow { opacity:0; }
  @keyframes gd-pulse { 0%{transform:scale(.78);opacity:0} 35%{opacity:.28} 100%{transform:scale(1.14);opacity:0} }
  .gd-update-emblem { position:relative; width:46px; height:46px; background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-color:var(--studio-outline,var(--border)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 13%,transparent),0 3px 8px var(--studio-shadow,transparent); }
  .gd-update-close { width:34px; height:34px; background:var(--input); border:1px solid var(--border); }
  .gd-update-versions { background:var(--input); box-shadow:inset 0 2px 5px var(--studio-shadow,transparent); }
  .gd-update-versions strong { border:1px solid var(--studio-outline,var(--border)); border-radius:7px; padding:3px 7px; background:var(--card); }
  .gd-update-versions small { max-width:100%; }
  .gd-update-later { background:linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))); border-color:var(--border); color:var(--studio-text,var(--text)); }
  .gd-update-safe { border-top:1px solid var(--border); padding-top:10px; }
  @media (hover:hover) and (pointer:fine) and (prefers-reduced-motion:no-preference) { .gd-update-later:hover,.gd-update-close:hover { border-color:var(--studio-outline,var(--accent)); } }
  @media (prefers-reduced-motion:reduce),(forced-colors:active) { .gd-update-pop { transform:none !important; opacity:1 !important; } .gd-update-glow,.gd-update-emblem { animation:none; } .gd-update-pop .gd-update-primary:hover { transform:none; transition:none; } .gd-update-actions button { transition:none; } }
  @media (forced-colors:active) { .gd-update-pop,.gd-update-emblem,.gd-update-versions,.gd-update-versions strong,.gd-update-close,.gd-update-later { background:Canvas; color:CanvasText; border-color:CanvasText; box-shadow:none; } .gd-update-glow,.gd-update-pop::before { display:none; } .gd-update-safe { border-color:CanvasText; } .gd-update-pop button:focus-visible { outline-color:Highlight; } }

  /* A10 — static notification materials, independent from surrounding view. */
  @media (forced-colors:none) {
    .gd-update-pop {
      background:var(--gd-material-panel,linear-gradient(150deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card))));
      box-shadow:var(--gd-material-depth,inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 5px 12px var(--studio-shadow,rgba(0,0,0,.2)),0 18px 38px var(--studio-shadow,rgba(0,0,0,.2)));
    }
  }
  .gd-update-close { flex-shrink:0; }
  @media (max-width:380px) { .gd-update-actions button { flex-basis:100%; } .gd-update-versions small { margin-left:0; } }

</style>
