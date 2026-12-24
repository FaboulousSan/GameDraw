<script lang="ts">
  import { modalWindowDrag } from "./native-modal-drag";
  import { importModal } from "./import-modal.mjs";
  import { drawResultMotion } from "./theme-motion.mjs";
  import { onMount } from "svelte";
  import { X, FileUp, ClipboardList, Check } from "@lucide/svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { api } from "./api";
  import { parseListeTexte, parseCsv, type LigneImport } from "./library";
  import type { StatutDefinition } from "./types";
  import { langueApp, tr } from "./i18n";

  let {
    statutsConnus,
    onImport,
    onClose,
  }: {
    statutsConnus: StatutDefinition[];
    onImport: (lignes: LigneImport[]) => Promise<void>;
    onClose: () => void;
  } = $props();

  let texte = $state("");
  let erreur = $state<string | null>(null);
  let dragOver = $state(false);
  let succes = $state(false);
  let lectureEnCours = $state(false);
  let saving = $state(false);
  let selecteurOuvert = $state(false);
  let disposed = false;
  function close() { if (!saving && !selecteurOuvert) onClose(); }
  let dernierTraitement = 0;

  // Vrai glisser-déposer natif (chemins de fichiers réels, pas juste l'API
  // HTML5 qui ne donne pas le chemin dans un webview). Un bug connu de
  // Tauri déclenche parfois l'événement "drop" deux fois pour un seul
  // dépôt — le garde-fou de 500ms ci-dessous l'empêche de traiter deux fois.
  onMount(() => {
    let unlisten: (() => void) | null = null;
    void getCurrentWebview().onDragDropEvent((event) => {
      if (disposed) return;
      if (event.payload.type === "over") {
        dragOver = true;
      } else if (event.payload.type === "drop") {
        dragOver = false;
        if (selecteurOuvert || lectureEnCours || saving || succes) return;
        const maintenant = Date.now();
        if (maintenant - dernierTraitement < 500) return;
        dernierTraitement = maintenant;
        const chemin = event.payload.paths?.[0];
        if (chemin) void traiterFichier(chemin);
      } else {
        dragOver = false;
      }
    }).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    }).catch(() => {
      // Le bouton de sélection de fichier reste disponible.
      if (!disposed) dragOver = false;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  function lignesDepuisFichier(chemin: string, contenu: string): LigneImport[] | null {
    const ext = chemin.split(".").pop()?.toLowerCase();
    if (ext === "csv") {
      const lignes = parseCsv(contenu, statutsConnus);
      return lignes.length > 0 ? lignes : null;
    }
    if (ext === "txt") {
      const lignes = parseListeTexte(contenu);
      return lignes.length > 0 ? lignes : null;
    }
    return null;
  }

  async function traiterFichier(chemin: string) {
    if (selecteurOuvert || lectureEnCours || saving || succes || disposed) return;
    lectureEnCours = true;
    erreur = null;
    try {
      const contenu = await api.readTextFile(chemin);
      if (disposed) return;
      const lignes = lignesDepuisFichier(chemin, contenu);
      if (!lignes) {
        const bas = chemin.toLowerCase();
        erreur = bas.endsWith(".csv")
          ? tr($langueApp, "Aucune ligne de jeu valide dans ce CSV (colonne Nom requise).", "No valid game rows in this CSV (Nom column required).")
          : bas.endsWith(".txt")
            ? tr($langueApp, "Fichier texte vide.", "Empty text file.")
            : tr($langueApp, "Formats acceptés : .csv ou .txt.", "Supported formats: .csv or .txt.");
        return;
      }
      await confirmerImport(lignes);
    } catch (e) {
      if (!disposed) erreur = String(e);
    } finally {
      lectureEnCours = false;
    }
  }

  async function choisirFichier() {
    if (selecteurOuvert || lectureEnCours || saving || succes || disposed) return;
    selecteurOuvert = true;
    erreur = null;
    try {
      const selection = await open({ multiple: false, filters: [{ name: "Liste de jeux", extensions: ["csv", "txt"] }] });
      if (disposed || !selection || Array.isArray(selection)) return;
      selecteurOuvert = false;
      await traiterFichier(selection);
    } catch (e) {
      if (!disposed) erreur = `${tr($langueApp, "Impossible d'ouvrir le sélecteur de fichier", "Unable to open the file picker")} : ${String(e)}`;
    } finally { selecteurOuvert = false; }
  }

  function importerTexteColle() {
    if (selecteurOuvert || saving || lectureEnCours || succes || disposed) return;
    const lignes = parseListeTexte(texte);
    if (lignes.length === 0) {
      erreur = tr($langueApp, "Colle au moins un nom de jeu, un par ligne.", "Paste at least one game name, one per line.");
      return;
    }
    void confirmerImport(lignes);
  }

  async function confirmerImport(lignes: LigneImport[]) {
    if (saving || succes || disposed) return;
    erreur = null;
    saving = true;
    try {
      await onImport(lignes);
      if (disposed) return;
      succes = true;
    } catch (e) { if (!disposed) erreur = String(e); }
    finally { saving = false; }
  }
</script>

<dialog class="gd-import-dialog" use:importModal={close} aria-labelledby="import-list-title" aria-busy={saving || lectureEnCours || selecteurOuvert}>
  <div class="gd-import-content">
    <header class="gd-import-heading" use:modalWindowDrag>
      <span class="gd-import-emblem"><svg viewBox="0 0 56 56" aria-hidden="true"><circle cx="28" cy="28" r="24" fill="none" stroke="currentColor" stroke-dasharray="2 5"/><path d="M28 4a24 24 0 0 1 24 24" stroke="currentColor" fill="none" stroke-width="2" stroke-linecap="round"/></svg><ClipboardList size={23}/></span>
      <div><h2 id="import-list-title">{tr($langueApp, "Importer une liste", "Import a list")}</h2><p>{tr($langueApp, "Texte ou fichier local · doublons ignorés", "Text or local file · duplicates skipped")}</p></div>
      <button class="gd-import-close gd-dialog-close" onclick={close} disabled={saving || selecteurOuvert} aria-label={tr($langueApp, "Fermer", "Close")}><X size={18}/></button>
    </header>

    {#if succes}
      <div class="succes gd-import-success" role="status">
        <span class="gd-import-emblem gd-import-success-icon"><svg viewBox="0 0 56 56" use:drawResultMotion={true} aria-hidden="true"><circle data-result-ring cx="28" cy="28" r="24" pathLength="1" stroke-dasharray="1" stroke="currentColor" stroke-width="2" fill="none" transform="rotate(-90 28 28)"/></svg><Check size={25}/></span>
        <p>{tr($langueApp, "Import réussi", "Import successful")}</p>
      </div>
      <button class="btn-action gd-glossy-primary" onclick={close}>{tr($langueApp, "Terminer", "Done")}</button>
    {:else}

      <label class="eyebrow" for="import-list-text">{tr($langueApp, "Coller une liste (un nom par ligne)", "Paste a list (one name per line)")}</label>
      <textarea id="import-list-text" disabled={saving || lectureEnCours || selecteurOuvert} rows="5" placeholder={"Hadès\nCeleste\nBaldur's Gate 3"} bind:value={texte}></textarea>
      <button class="btn-action gd-glossy-primary" onclick={importerTexteColle} disabled={!texte.trim() || saving || lectureEnCours || selecteurOuvert}>
        <ClipboardList size={16} strokeWidth={2.2} />
        {saving ? tr($langueApp, "Enregistrement…", "Saving…") : tr($langueApp, "Importer le texte collé", "Import pasted text")}
      </button>

      <div class="separateur"><span>{tr($langueApp, "ou", "or")}</span></div>

      <button class="zone-depot" class:dragover={dragOver} onclick={choisirFichier} disabled={lectureEnCours || saving || selecteurOuvert}>
        <FileUp size={28} strokeWidth={1.8} />
        <p class="zone-titre">{selecteurOuvert ? tr($langueApp, "Sélection du fichier…", "Choosing file…") : lectureEnCours ? tr($langueApp, "Lecture du fichier…", "Reading file…") : tr($langueApp, "Glisse un fichier ici", "Drop a file here")}</p>
        <p class="zone-sous-titre">{tr($langueApp, ".csv ou .txt — ou clique pour choisir", ".csv or .txt — or click to choose")}</p>
      </button>
      <p class="aide">
        {tr($langueApp, "CSV : colonne", "CSV: column")} <code>Nom</code> {tr($langueApp, "obligatoire", "required")} ; <code>Statut</code>, <code>Tags</code>, <code>Description</code>, <code>Commentaire</code> {tr($langueApp, "optionnelles. TXT : un nom par ligne.", "optional. TXT: one name per line.")}
      </p>

      {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
    {/if}
  </div>
</dialog>

<style>
  textarea {
    background: color-mix(in srgb, var(--input) 85%, transparent);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 8px 10px;
    font-family: var(--font-mono);
    font-size: 0.82rem;
    width: 100%;
    resize: vertical;
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }
  textarea:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .btn-action {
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
    transition: transform 0.15s var(--spring), filter 0.15s ease;
  }
  .btn-action:hover:not(:disabled) {
    transform: translateY(-1px);
  }
  .btn-action:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .separateur {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--muted);
    font-size: 0.78rem;
    margin: 4px 0;
  }
  .separateur::before,
  .separateur::after {
    content: "";
    flex: 1;
    height: 1px;
    background: var(--border);
  }

  /* Zone de dépôt — le cœur du côté "moderne" demandé : bordure en
     pointillés qui réagit au survol ET au vrai glisser-déposer natif. */
  .zone-depot {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: var(--space-4) var(--space-3);
    border: 2px dashed var(--border);
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--input) 40%, transparent);
    color: var(--muted);
    cursor: pointer;
    transition: border-color 0.2s ease, background-color 0.2s ease, transform 0.2s var(--spring);
  }
  .zone-depot:hover:not(:disabled) {
    border-color: color-mix(in srgb, var(--accent) 60%, var(--border));
    color: var(--text);
  }
  .zone-depot.dragover:not(:disabled) {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    color: var(--text);
    
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .zone-titre {
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.9rem;
    margin: 4px 0 0;
    color: inherit;
  }
  .zone-sous-titre {
    font-size: 0.76rem;
    margin: 0;
    color: var(--muted);
  }

  .aide {
    color: var(--muted);
    font-size: 0.76rem;
    margin: 0;
  }
  .aide code {
    font-family: var(--font-mono);
    background: color-mix(in srgb, var(--input) 80%, transparent);
    padding: 0 4px;
    border-radius: 3px;
  }

  .erreur {
    color: var(--studio-danger-ink,var(--danger));
    overflow-wrap:anywhere;
    font-size: 0.82rem;
    margin: 0;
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
