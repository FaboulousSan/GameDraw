<script lang="ts">
  import { TriangleAlert } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { modalWindowDrag } from "./native-modal-drag";
  import { langueApp, tr } from "./i18n";
  import { motionConfirmation } from "./ui-motion";

  let { message, onConfirm, onCancel }: { message: string; onConfirm: () => void; onCancel: () => void } = $props();

  let dialogEl: HTMLDialogElement;
  let settled = false;
  // The dialog can receive a keyboard activation and a click before unmount.
  function settle(confirmed: boolean) {
    if (settled) return;
    settled = true;
    if (dialogEl?.open) dialogEl.close();
    if (confirmed) onConfirm(); else onCancel();
  }
  onMount(() => {
    dialogEl.showModal();
    dialogEl.querySelector<HTMLButtonElement>(".annuler")?.focus();
    const motion = motionConfirmation(dialogEl);
    return () => { motion.destroy(); if (dialogEl?.open) dialogEl.close(); };
  });
</script>

<!-- La confirmation doit elle aussi vivre dans la top-layer, au-dessus de
     la fiche modale native, sans être cachée derrière elle. -->
<dialog bind:this={dialogEl} class="confirmation-dialog" aria-labelledby="confirmation-heading" aria-describedby="confirmation-message"
  oncancel={(event) => { event.preventDefault(); settle(false); }}>
  <div class="confirmation-content">
    <header class="confirmation-heading" use:modalWindowDrag>
    <span class="confirmation-emblem" aria-hidden="true"><svg class="confirmation-ring" viewBox="0 0 56 56" fill="none"><circle cx="28" cy="28" r="26" stroke="currentColor" stroke-width="1" stroke-dasharray="3 5"/><path d="M28 2a26 26 0 0 1 26 26" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg><TriangleAlert size={25} strokeWidth={2.2}/></span>
    <h2 id="confirmation-heading">{tr($langueApp, "Confirmation", "Confirmation")}</h2>
    </header>
    <p id="confirmation-message" class="message">{message}</p>
    <div class="actions">
      <button class="annuler" type="button" onclick={() => settle(false)}>{tr($langueApp, "Annuler", "Cancel")}</button>
      <button class="continuer" type="button" onclick={() => settle(true)}>{tr($langueApp, "Continuer", "Continue")}</button>
    </div>
  </div>
</dialog>

<style>
  .confirmation-dialog {
    position:fixed; inset:0; margin:auto; width:min(420px, calc(100vw - 24px)); max-width:none;
    max-height:calc(100dvh - 24px); overflow-y:auto; border:1px solid var(--border);
    border-radius:20px; padding:0; color:var(--text);
    overscroll-behavior:contain; box-shadow:0 12px 28px var(--studio-shadow,#0002),0 28px 64px #0005,inset 0 1px color-mix(in srgb,var(--text) 16%,transparent);
    background:var(--gd-material-panel,linear-gradient(145deg, var(--studio-top,var(--card)), var(--studio-bottom,var(--card))));
  }
  .confirmation-dialog::backdrop { background:rgba(0,0,0,.55); }
  .confirmation-content {
    width: 100%;
    padding: clamp(14px, 4vw, 26px);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-3);
    text-align: center;
  }

  .confirmation-heading { display:grid; justify-items:center; gap:var(--space-2); width:100%; min-width:0; }
  .confirmation-emblem { position:relative; flex:none; display:grid; place-items:center; width:58px; height:58px; border-radius:17px; color:var(--studio-danger-ink,var(--danger)); background:var(--input); border:1px solid var(--studio-outline,var(--accent)); box-shadow:inset 0 1px color-mix(in srgb,var(--text) 15%,transparent),0 4px 10px var(--studio-shadow,#0002); }
  .confirmation-ring { position:absolute; inset:3px; width:50px; height:50px; opacity:.65; pointer-events:none; }
  h2 { font-family:var(--font-display); font-size:1.15rem; line-height:1.2; margin:0; color:var(--studio-text,var(--text)); }
  .message {
    color: var(--studio-text,var(--text));
    font-family: var(--font-body);
    font-size: 0.95rem;
    margin: 0;
    line-height: 1.55;
    overflow-wrap: anywhere;
    min-width: 0;
  }

  .actions {
    display: flex;
    gap: var(--space-2);
    width: 100%;
  }

  button {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    min-height:40px; padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 0.9rem;
    cursor: pointer;
    transition: border-color 140ms var(--ui-ease), background-color 140ms var(--ui-ease);
  }

  button:focus-visible { outline:2px solid var(--studio-outline,var(--accent)); outline-offset:3px; }
  @media (hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference) and (forced-colors: none) {
    button:hover { border-color:var(--studio-ink,var(--accent)); }
    button:active { box-shadow:inset 0 0 0 2px var(--studio-outline,var(--accent)); }
  }

  .annuler {
    background: var(--input);
    box-shadow:inset 0 1px color-mix(in srgb,var(--text) 12%,transparent);
    color: var(--studio-text, var(--text));
    border: 1px solid var(--border);
  }

  .continuer {
    background: var(--accent);
    box-shadow: inset 0 1px color-mix(in srgb, var(--on-accent) 15%, transparent);
    color: var(--on-accent);
    border:1px solid var(--studio-outline,var(--accent));
  }
  @media (pointer:coarse) { button { min-height:44px; } }
  :global(:root[data-gd-navigation-eco="on"]) button { transition:none; }
  @media (max-width:340px) { .actions { flex-direction:column; } }
  @media (prefers-reduced-motion: reduce) {
    button { transition:none; }
  }

  @media (forced-colors: active) { .confirmation-dialog,.confirmation-emblem,button { box-shadow:none; border:1px solid ButtonText; } button { transition:none; } button:focus-visible { outline-color:Highlight; } }

</style>
