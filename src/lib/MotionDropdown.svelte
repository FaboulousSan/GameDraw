<script lang="ts">
  import { ChevronDown, Check, Palette } from '@lucide/svelte';
  import { motionContextMenu } from './ui-motion';
  import { motionDropdown } from './motion-dropdown.mjs';
  let { id, label, value, items, onChange, compact = false, iconOnly = false }: {
    id: string; label: string; value: string; items: { value: string; label: string; swatch?: string }[];
    onChange: (value: string) => void; compact?: boolean; iconOnly?: boolean;
  } = $props();
  const current = $derived(items.find(item => item.value === value));
</script>
<div class="gd-dropdown" class:compact class:iconOnly use:motionDropdown={motionContextMenu}>
  <button type="button" class="gd-dropdown-trigger" data-dropdown-trigger title={`${label}: ${current?.label ?? value}`} aria-label={`${label}: ${current?.label ?? value}`} aria-haspopup="listbox" aria-controls={id} aria-expanded="false">
    {#if compact}<Palette size={16} strokeWidth={2} />{/if}
    {#if !iconOnly}
      {#if current?.swatch}<span class="gd-dropdown-swatch" style:background={current.swatch} aria-hidden="true"></span>{/if}
      <span class="gd-dropdown-label">{current?.label ?? value}</span>
      <span class="gd-dropdown-chevron"><ChevronDown size={16} /></span>
    {/if}
  </button>
  <div {id} class="gd-dropdown-menu" data-dropdown-menu role="listbox" aria-label={label} hidden>
    {#each items as item (item.value)}
      <button type="button" role="option" tabindex="-1" data-label={item.label} aria-selected={value === item.value} class="gd-dropdown-item" onclick={() => { if (item.value !== value) onChange(item.value); }}>
        {#if item.swatch}<span class="gd-dropdown-swatch" style:background={item.swatch} aria-hidden="true"></span>{/if}
        <span class="gd-dropdown-label">{item.label}</span>
        <span class="gd-dropdown-check" aria-hidden="true">{#if value === item.value}<Check size={16} strokeWidth={2.5} />{/if}</span>
      </button>
    {/each}
  </div>
</div>
