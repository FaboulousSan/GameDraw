<script lang="ts">
  import { Languages, Monitor, Check } from "@lucide/svelte";
  import { onMount } from "svelte";
  import type { LangueApp } from "./i18n";
  import type { ThemeName } from "./types";
  import { THEME_ORDER, THEME_LABELS, themePreviewStyle } from "./themes";

  let {
    detectedLang,
    currentLang,
    currentTheme,
    errorMessage = null,
    onChoose,
  } = $props<{
    detectedLang: LangueApp;
    currentLang: LangueApp;
    currentTheme: ThemeName;
    errorMessage?: string | null;
    onChoose: (langue: LangueApp, theme: ThemeName) => void | Promise<void>;
  }>();

  // svelte-ignore state_referenced_locally
  let selectedTheme = $state<ThemeName>(currentTheme);
  const detectionLabel = $derived(
    detectedLang === "fr" ? "Français / French" : "English / Anglais"
  );

  let dialogEl: HTMLDialogElement;

  onMount(() => {
    if (!dialogEl.open) dialogEl.showModal();
    requestAnimationFrame(() => {
      dialogEl.querySelector<HTMLButtonElement>(".language-choice.active")?.focus();
    });
    return () => {
      if (dialogEl.open) dialogEl.close();
    };
  });
</script>

<dialog bind:this={dialogEl} class="language-dialog" aria-labelledby="language-title" aria-describedby="language-description" oncancel={(event) => event.preventDefault()}>
    <div class="language-icon" aria-hidden="true"><Languages size={28} strokeWidth={2.1} /></div>
    <p class="language-kicker">Premier lancement · First launch</p>
    <h2 id="language-title">Choisissez votre langue <span>/ Choose your language</span></h2>
    <p id="language-description" class="language-description">
      GameDraw utilise la langue de votre système comme suggestion. Vous pourrez modifier ce choix à tout moment dans
      <strong>Options → À propos</strong>.
      <span>GameDraw uses your system language as the suggested choice. You can change it later in <strong>Settings → About</strong>.</span>
    </p>

    <div class="language-detected">
      <Monitor size={16} strokeWidth={2} />
      <span>Langue système détectée / Detected system language:</span>
      <strong>{detectionLabel}</strong>
    </div>

    <div class="first-theme">
      <label for="first-theme-select">Thème / Theme</label>
      <div class="first-theme-row"><span class="first-theme-swatch" style={themePreviewStyle(selectedTheme)} aria-hidden="true"></span><select id="first-theme-select" class="gd-native-select" bind:value={selectedTheme}>{#each THEME_ORDER as theme}<option value={theme}>{THEME_LABELS[theme]}</option>{/each}</select></div>
      <small>Modifiable dans Options → Apparence / Change in Settings → Appearance</small>
    </div>
    <div class="language-choices" role="group" aria-label="Choix de la langue / Language selection">
      <button
        type="button"
        class="language-choice"
        class:active={currentLang === "fr"}
        aria-pressed={currentLang === "fr"}
        onclick={() => void onChoose("fr", selectedTheme)}
      >
        <span class="flag" aria-hidden="true">🇫🇷</span>
        <span class="choice-text"><strong>Français</strong><small>Interface en français</small></span>
        {#if currentLang === "fr"}<span class="choice-check" aria-hidden="true"><Check size={18} strokeWidth={2.4} /></span>{/if}
      </button>
      <button
        type="button"
        class="language-choice"
        class:active={currentLang === "en"}
        aria-pressed={currentLang === "en"}
        onclick={() => void onChoose("en", selectedTheme)}
      >
        <span class="flag" aria-hidden="true">🇬🇧</span>
        <span class="choice-text"><strong>English</strong><small>English interface</small></span>
        {#if currentLang === "en"}<span class="choice-check" aria-hidden="true"><Check size={18} strokeWidth={2.4} /></span>{/if}
      </button>
    </div>

    {#if errorMessage}
      <p class="language-error" role="alert">{errorMessage}</p>
    {/if}

    <p class="language-note">Le choix est enregistré localement · Your choice is stored locally</p>
  </dialog>

<style>
  .first-theme { display:grid; gap:6px; margin:12px 0; text-align:left; }
  .first-theme-row { display:flex; align-items:center; gap:8px; min-width:0; }
  .first-theme-row select { flex:1; min-width:0; }
  .first-theme-swatch { width:32px; height:32px; border:1px solid var(--border); border-radius:8px; flex:none; background:var(--preview-accent,var(--accent)); }
  .first-theme small { color:var(--muted); }
  .language-dialog {
    position: relative;
    width: min(620px, calc(100vw - 28px));
    max-width: none;
    max-height: calc(100vh - 28px);
    margin: auto;
    padding: clamp(24px, 5vw, 38px);
    border: 1px solid color-mix(in srgb, var(--accent) 38%, var(--border));
    border-radius: calc(var(--radius) + 6px);
    background: linear-gradient(145deg, color-mix(in srgb, var(--card) 95%, var(--accent) 5%), var(--card));
    color: var(--text);
    box-shadow: 0 28px 80px rgba(0, 0, 0, 0.48), 0 0 50px color-mix(in srgb, var(--accent) 13%, transparent);
  }

  .language-dialog::backdrop {
    background: color-mix(in srgb, var(--darkbg) 82%, transparent);

  }

  .language-icon {
    width: 56px;
    height: 56px;
    display: grid;
    place-items: center;
    border-radius: 16px;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--input));
    border: 1px solid color-mix(in srgb, var(--accent) 32%, var(--border));
    margin-bottom: 18px;
  }

  .language-kicker {
    margin: 0 0 6px;
    font-family: var(--font-display);
    font-weight: 700;
    letter-spacing: .13em;
    text-transform: uppercase;
    font-size: .72rem;
    color: var(--accent);
  }

  h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: clamp(1.65rem, 4vw, 2.25rem);
    line-height: 1.05;
    color: var(--text);
  }

  h2 span {
    color: var(--muted);
    font-weight: 500;
  }

  .language-description {
    margin: 16px 0 18px;
    line-height: 1.6;
    color: var(--muted);
  }

  .language-description > span {
    display: block;
    margin-top: 5px;
  }

  .language-detected {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px;
    padding: 10px 12px;
    margin-bottom: 18px;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--input) 75%, transparent);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: .83rem;
  }

  .language-detected strong { color: var(--text); }

  .language-choices {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }

  .language-choice {
    position: relative;
    min-height: 92px;
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
    padding: 16px;
    color: var(--text);
    background: color-mix(in srgb, var(--input) 82%, transparent);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    transition: transform .18s var(--spring), border-color .18s ease, background-color .18s ease, box-shadow .18s ease;
  }

  .language-choice:hover {
    border-color: color-mix(in srgb, var(--accent) 70%, var(--border));
  }

  .language-choice.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--input));
    box-shadow: 0 8px 26px color-mix(in srgb, var(--accent) 14%, transparent);
  }

  .flag { font-size: 1.8rem; line-height: 1; }
  .choice-text { display: flex; flex-direction: column; gap: 3px; }
  .choice-text strong { font-family: var(--font-display); font-size: 1.05rem; }
  .choice-text small { color: var(--muted); font-size: .75rem; }
  .choice-check { position: absolute; top: 12px; right: 12px; color: var(--accent); }

  .language-error {
    margin: 14px 0 0;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    color: var(--danger);
    background: color-mix(in srgb, var(--danger) 10%, transparent);
    border: 1px solid color-mix(in srgb, var(--danger) 35%, transparent);
    font-size: .82rem;
  }

  .language-note {
    margin: 16px 0 0;
    text-align: center;
    color: var(--muted);
    font-size: .74rem;
  }

  @media (max-width: 560px) {
    .language-choices { grid-template-columns: 1fr; }
  }

  /* T8L — opaque satin and faceted choice controls */
  .language-dialog { position:fixed; inset:0; max-height:calc(100dvh - 28px); overflow:auto; overscroll-behavior:contain; padding:clamp(16px,4vw,32px); background:var(--gd-material-panel,linear-gradient(145deg,var(--studio-top,var(--card)),var(--studio-bottom,var(--card)))); color:var(--studio-text,var(--text)); box-shadow:0 12px 28px var(--studio-shadow,#0002),0 28px 64px #0005,inset 0 1px color-mix(in srgb,var(--text) 16%,transparent); }
  .language-dialog::backdrop { background:#0009; }
  .language-icon,.language-detected,.language-choice { background:var(--input); color:var(--studio-text,var(--text)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent),0 3px 8px var(--studio-shadow,#0002); }
  .language-icon { color:var(--studio-ink,var(--accent)); border-color:var(--studio-outline,var(--accent)); }
  .language-kicker,.choice-check { color:var(--studio-ink,var(--accent)); }
  h2,.language-detected strong { color:var(--studio-text,var(--text)); overflow-wrap:anywhere; }
  h2 span,.language-description,.choice-text small,.language-note,.language-detected { color:var(--studio-muted,var(--muted)); }
  .language-choice { min-width:0; padding:14px 38px 14px 14px; cursor:pointer; transition:border-color 150ms ease,box-shadow 150ms ease; }
  .language-choice.active { background:var(--input); border-color:var(--studio-outline,var(--accent)); box-shadow:inset 3px 0 var(--studio-outline,var(--accent)),inset 0 1px color-mix(in srgb,var(--text) 14%,transparent),0 4px 12px var(--studio-shadow,#0002); }
  .choice-text { min-width:0; overflow-wrap:anywhere; }
  .choice-check { top:50%; right:12px; transform:translateY(-50%); display:grid; place-items:center; width:24px; height:24px; border:1px solid var(--studio-outline,var(--accent)); border-radius:8px; }
  .language-choice:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:3px; }
  .language-error { color:var(--studio-danger-ink,var(--danger)); background:var(--input); overflow-wrap:anywhere; }
  @media (prefers-reduced-motion: reduce), (forced-colors: active) { .language-choice { transition:none; } }
  @media (forced-colors: active) { .language-dialog,.language-icon,.language-detected,.language-choice,.choice-check,.language-error { border:1px solid ButtonText; box-shadow:none; } .language-choice.active { border:2px solid Highlight; box-shadow:none; } .language-choice:focus-visible { outline:2px dashed Highlight; } }

</style>
