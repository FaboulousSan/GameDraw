<script lang="ts">
  import MotionDropdown from './MotionDropdown.svelte';
  import { THEME_ORDER, THEME_LABELS, THEMES } from './themes';
  import type { ThemeName } from './types';
  let { value, onChange, langue = 'fr' }: { value: ThemeName; onChange: (t: ThemeName) => void; langue?: string } = $props();
  const items = THEME_ORDER.map(t => ({ value: t, label: THEME_LABELS[t], swatch: THEMES[t].accent }));
</script>
<MotionDropdown id="header-theme-list" label={langue === 'en' ? 'Theme' : 'Thème'} {value} {items} compact iconOnly onChange={v => onChange(v as ThemeName)} />
