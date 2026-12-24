<script lang="ts">
  import { modalWindowDrag } from "./native-modal-drag";
  import { onDestroy } from "svelte";
  import { importModal } from "./import-modal.mjs";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { X, Loader2, Download, Check } from "@lucide/svelte";
  import { api, type SteamGame } from "./api";
  import { langueApp, tr } from "./i18n";

  let {
    steamApiKey,
    steamId64,
    onImport,
    onClose,
  }: {
    steamApiKey: string;
    steamId64: string;
    onImport: (noms: string[]) => Promise<void>;
    onClose: () => void;
  } = $props();

  let enCours = $state(false);
  let erreur = $state<string | null>(null);
  let jeux = $state<SteamGame[] | null>(null);
  let selection = $state<Set<number>>(new Set());
  let succes = $state(false);
  let saving = $state(false);
  let disposed = false;
  onDestroy(() => { disposed = true; });
  function close() { if (!saving) onClose(); }

  async function recuperer() {
    if (disposed || saving || enCours || succes) return;
    if (!steamApiKey.trim() || !steamId64.trim()) {
      jeux = null;
      selection = new Set();
      erreur = tr($langueApp, "Renseigne ta clé API Steam et ton SteamID64 dans Options → Connexion.", "Enter your Steam API key and SteamID64 in Settings → Connections.");
      return;
    }
    enCours = true;
    erreur = null;
    jeux = null;
    selection = new Set();
    try {
      const fetched = await api.steamOwnedGames(steamApiKey, steamId64);
      if (disposed) return;
      jeux = [...new Map(fetched.map(j => [j.appid, j])).values()];
      selection = new Set(jeux.map((j) => j.appid));
    } catch (e) {
      if (!disposed) erreur = String(e);
    } finally {
      enCours = false;
    }
  }

  function basculer(appid: number) {
    if (saving || enCours || succes || disposed || !jeux?.some(j => j.appid === appid)) return;
    const s = new Set(selection);
    if (s.has(appid)) s.delete(appid);
    else s.add(appid);
    selection = s;
  }

  async function importer() {
    if (!jeux || saving || enCours || succes || disposed) return;
    const noms = jeux.filter((j) => selection.has(j.appid)).map((j) => j.nom);
    if (!noms.length) return;
    saving = true;
    erreur = null;
    try {
      await onImport(noms);
      if (disposed) return;
      succes = true;
    } catch (e) { if (!disposed) erreur = String(e); }
    finally { saving = false; }
  }
</script>

<dialog class="gd-import-dialog" use:importModal={close} aria-labelledby="steam-import-title" aria-busy={saving || enCours}>
  <div class="gd-import-content">
    <header class="gd-import-heading" use:modalWindowDrag>
      <span class="gd-import-emblem"><svg viewBox="0 0 56 56" aria-hidden="true"><circle cx="28" cy="28" r="24" fill="none" stroke="currentColor" stroke-dasharray="2 5"/><path d="M28 4a24 24 0 0 1 24 24" stroke="currentColor" fill="none" stroke-width="2" stroke-linecap="round"/></svg><Download size={23}/></span>
      <div><h2 id="steam-import-title">{tr($langueApp, "Import Steam", "Steam import")}</h2><p>{tr($langueApp, "Bibliothèque · sélection des jeux", "Library · game selection")}</p></div>
      <button class="gd-import-close gd-dialog-close" onclick={close} disabled={saving} aria-label={tr($langueApp, "Fermer", "Close")}><X size={18}/></button>
    </header>

    {#if succes}
      <div class="succes gd-import-success" role="status">
        <span class="gd-import-emblem gd-import-success-icon"><svg viewBox="0 0 56 56" use:drawResultMotion={true} aria-hidden="true"><circle data-result-ring cx="28" cy="28" r="24" pathLength="1" stroke-dasharray="1" stroke="currentColor" stroke-width="2" fill="none" transform="rotate(-90 28 28)"/></svg><Check size={25}/></span>
        <p>{tr($langueApp, "Import réussi", "Import successful")}</p>
      </div>
      <button class="btn-importer gd-glossy-primary" onclick={close}>{tr($langueApp, "Terminer", "Done")}</button>
    {:else}

      {#if !steamApiKey.trim() || !steamId64.trim()}
        <p class="renvoi-options">{tr($langueApp, "Renseigne ta clé API Steam et ton SteamID64 dans", "Enter your Steam API key and SteamID64 in")} <strong>{tr($langueApp, "Options → Connexion", "Settings → Connections")}</strong>.</p>
      {/if}

      <button class="btn-recuperer gd-glossy-primary" onclick={recuperer} disabled={enCours || saving}>
        {#if enCours}<Loader2 size={16} strokeWidth={2.2} class="spin" />{:else}<Download size={16} strokeWidth={2.2} />{/if}
        {enCours ? tr($langueApp, "Chargement de Steam…", "Loading Steam…") : tr($langueApp, "Récupérer la bibliothèque Steam", "Fetch Steam library")}
      </button>

      {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}

      {#if jeux}
        <div class="gd-import-selection"><p class="compte" role="status">{selection.size} / {jeux.length} {tr($langueApp, "sélectionnés", "selected")}</p><div class="gd-import-meter" aria-hidden="true"><span style:width={`${jeux.length ? selection.size / jeux.length * 100 : 0}%`}></span></div></div>
        <div class="liste-jeux">
          {#each jeux as j (j.appid)}
            <label class="ligne-jeu">
              <input type="checkbox" disabled={saving || enCours} checked={selection.has(j.appid)} onchange={() => basculer(j.appid)} />
              <span>{j.nom}</span>
            </label>
          {/each}
          {#if jeux.length === 0}
            <p class="placeholder-txt">{tr($langueApp, "Aucun jeu trouvé (profil privé ?).", "No games found (private profile?)")}</p>
          {/if}
        </div>
        <button class="btn-importer gd-glossy-primary" onclick={importer} disabled={selection.size === 0 || saving || enCours}>
          {saving ? tr($langueApp, "Enregistrement…", "Saving…") : tr($langueApp, `Importer la sélection (${selection.size})`, `Import selection (${selection.size})`)}
        </button>
      {/if}
    {/if}
  </div>
</dialog>

<style>
  .renvoi-options {
    color: var(--muted);
    font-size: 0.78rem;
    margin: 0;
  }
  .renvoi-options strong {
    color: var(--text);
  }

  .btn-recuperer,
  .btn-importer {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: var(--accent);
    color: var(--on-accent);
    border: none;
    border-radius: var(--radius-sm);
    padding: 8px 14px;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.9rem;
    cursor: pointer;
    margin-top: 4px;
  }
  .btn-recuperer:disabled,
  .btn-importer:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .erreur {
    color: var(--studio-danger-ink,var(--danger));
    overflow-wrap:anywhere;
    font-size: 0.82rem;
    margin: 0;
  }

  .compte {
    color: var(--muted);
    font-size: 0.82rem;
    margin: 4px 0 0;
  }

  .liste-jeux {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 260px;
    overflow-y: auto;
    background: color-mix(in srgb, var(--input) 60%, transparent);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 6px;
  }
  .ligne-jeu {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 6px;
    border-radius: 6px;
    font-size: 0.85rem;
    color: var(--text);
    cursor: pointer;
  }
  .ligne-jeu:hover {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .placeholder-txt {
    color: var(--muted);
    font-size: 0.82rem;
    margin: 4px;
  }

  .ligne-jeu span { min-width:0; overflow-wrap:anywhere; }
  .ligne-jeu input { accent-color:var(--accent); flex:none; }
  .ligne-jeu:focus-within { outline:1px solid var(--studio-outline,var(--accent)); }
  :global(.spin) {
    animation: spin 0.6s linear infinite;
  }
  @media (prefers-reduced-motion: reduce), (forced-colors: active) { :global(.spin) { animation:none; } }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .succes {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: var(--space-5) var(--space-3);
  }
  .succes p {
    font-family: var(--font-display);
    font-weight: 600;
    color: var(--text);
    margin: 0;
  }
</style>
