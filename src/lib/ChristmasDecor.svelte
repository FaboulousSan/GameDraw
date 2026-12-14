<script lang="ts">
  import ChristmasSanta from './ChristmasSanta.svelte';
  import { christmasSnowCount, christmasSnowX, christmasGarlandMotion, garlandPhases, garlandPalette, garlandIntensity, garlandDuration, observeChristmasRibbon, observeGarlandWidth, garlandLayout, christmasSnowMotion, christmasSantaMotion, type ChristmasSettings } from './christmas';
  let { settings, profile, visible, layer }: { settings: ChristmasSettings; profile: unknown; visible: boolean; layer: 'ribbon' | 'snow' } = $props();
  let ribbonVisible = $state(false);
  let garlandWidth = $state(320);
  const layout = $derived(garlandLayout(garlandWidth));
  const snowMotion = $derived(christmasSnowMotion(settings, profile, visible));
  const count = $derived(christmasSnowCount(profile));
  const motion = $derived(profile === 'eco' ? 'static' : settings.motion);
  const santaMotion = $derived(christmasSantaMotion(settings, profile, visible && ribbonVisible));
  const garlandMotion = $derived(christmasGarlandMotion(settings, profile, visible && ribbonVisible));
  const observeMotion = $derived(visible && motion !== 'static' && (settings.tree || settings.santa !== 'off' || (settings.garland && settings.garlandAnimated)));
  // Keep SVG groups stable when visibility or accessibility stops motion.
  const phases = $derived(garlandPhases(settings.garlandPattern, true, settings.garlandSpeed, layout.count));
  const duration = $derived(garlandDuration(settings.garlandPattern, settings.garlandSpeed));
  const intensity = $derived(garlandIntensity(settings.garlandIntensity));
  function observeRibbon(node: HTMLElement, enabled: boolean) {
    return observeChristmasRibbon(node, enabled, value => { ribbonVisible = value; });
  }
  function measureGarland(node: SVGSVGElement) {
    return observeGarlandWidth(node, value => { garlandWidth = value; });
  }
  const bulbs = $derived(garlandPalette(settings.garlandPalette).colors);
</script>
{#if layer === 'ribbon' && (settings.garland || settings.tree || settings.santa !== 'off')}
  <div class="christmas-ribbon" class:compact-ribbon={!settings.garland} use:observeRibbon={observeMotion} data-motion={visible && ribbonVisible ? motion : 'static'} aria-hidden="true">
    {#if settings.garland}
      <svg class="christmas-garland" data-garland-motion={garlandMotion} data-garland-pattern={settings.garlandPattern} style:--garland-duration={`${duration}s`} use:measureGarland viewBox={`0 0 ${layout.width} 44`} preserveAspectRatio="xMinYMid meet" fill="none">
        <path d={layout.wire} stroke="#39765e" stroke-width="2.6" stroke-linecap="round" vector-effect="non-scaling-stroke"/>
        <path d={layout.wire} stroke="#8ac6a0" stroke-width=".65" stroke-opacity=".7" vector-effect="non-scaling-stroke"/>
        {#each layout.positions as x, i (i)}
          <path d={`M${x} 17v6`} stroke="#39765e" stroke-width="2.5"/>
          <rect x={x-4} y="20" width="8" height="5.5" rx="1.5" fill="#39765e" stroke="#a0c9af" stroke-width=".7"/>
        {/each}
        {#each phases as group (group.phase)}
          <g class="christmas-bulb-phase" data-phase={group.phase} style:--bulb-delay={`${group.delay}s`}>
          {#each group.bulbs as i (i)}
          {@const color = bulbs[i % bulbs.length]}
          <g class="christmas-bulb" opacity={intensity.core} transform={`translate(${layout.positions[i]} 31) scale(1.38)`}>
            <ellipse cx="0" cy="0" rx={layout.haloRx} ry="8.1" fill={color} opacity={intensity.halo}/>
            <path d="M-2.7 -4.7Q-5 -2 -4.4 1.7Q-3.8 5.1 0 5.1Q3.8 5.1 4.4 1.7Q5 -2 2.7 -4.7Z" fill={color} stroke="#263b32" stroke-opacity=".28" stroke-width=".6"/>
            <path d="M-3 2Q0 5.4 3 2" stroke="#fff4da" stroke-opacity=".45" stroke-width=".7" fill="none"/>
            <ellipse cx="-1.3" cy="-1.6" rx="1.15" ry="1.8" fill="white" opacity=".8" transform="rotate(16 -1.3 -1.6)"/>
          </g>
          {/each}
          </g>
        {/each}
      </svg>
    {/if}
    {#if settings.tree || settings.santa !== 'off'}
      <div class="christmas-stage">
    {#if settings.tree}
      <svg class="christmas-tree" viewBox="0 0 64 68" fill="none">
        <g class="christmas-star">
          <path d="M32 1 34.6 7.7 42 8.2 36.3 13 38.2 20 32 16.1 25.8 20 27.7 13 22 8.2 29.4 7.7Z" fill="#edc46f" stroke="#b58b3b" stroke-width=".65" stroke-linejoin="round"/>
          <path d="M32 3.8 30.5 9.5 25.8 9.9 29.6 12.5 28.5 16.8 32 14.2Z" fill="#fff1bb" opacity=".8"/>
        </g>
        <path d="M32 13 13 35H22L7 53H27V62H37V53H57L42 35H51Z" fill="#23694f" stroke="#65a68a" stroke-width="1.2" stroke-linejoin="round"/>
        <path d="M32 17 20 33H32L14 50H32Z" fill="#8ac6a0" opacity=".2"/>
        <path d="M32 17 46 33H36L50 50H32Z" fill="#123e35" opacity=".28"/>
        <path d="M21 28 32 32 43 28M15 42 32 47 49 42" stroke="#a5d6b7" stroke-opacity=".35" stroke-width=".8" stroke-linecap="round"/>
        <path d="M19 30Q32 37 45 30M13 44Q32 53 51 44" stroke="#e9bc63" stroke-width="1.4" stroke-linecap="round"/>
        <g class="christmas-ornament" transform="translate(28 30)">
          <circle r="3" fill="#f2cb75" stroke="#ac7b30" stroke-width=".45"/><circle cx="-.9" cy="-1" r=".95" fill="#fff5da"/>
        </g>
        <g class="christmas-ornament" transform="translate(38 38)">
          <circle r="3" fill="#d96d74" stroke="#9b3e50" stroke-width=".45"/><circle cx="-.9" cy="-1" r=".95" fill="#fff5da"/>
        </g>
        <circle cx="21" cy="47" r="3" fill="#a7d9f5"/><circle cx="20.1" cy="46" r=".8" fill="#fff5da"/>
        <circle cx="43" cy="48" r="3" fill="#f2cb75"/><circle cx="42.1" cy="47" r=".8" fill="#fff5da"/>
        <rect x="5" y="54" width="17" height="12" rx="2" fill="#a63e50"/><path d="M13.5 54V66M5 58H22" stroke="#f4d18a" stroke-width="2"/>
        <rect x="44" y="55" width="15" height="11" rx="2" fill="#456d99"/><path d="M51.5 55V66M44 59H59" stroke="#f4d18a" stroke-width="2"/>
        <path d="M13.5 54C6 52 9 48 13.5 54C18 48 21 52 13.5 54ZM51.5 55C45 53 48 50 51.5 55C55 50 58 53 51.5 55Z" stroke="#f4d18a" stroke-width=".9" stroke-linejoin="round"/>
      </svg>
    {/if}
        {#if settings.santa !== 'off'}
          <div class="christmas-flight-track" data-santa={settings.santa} data-santa-motion={santaMotion}>
            <div class="christmas-flyer"><div class="christmas-flyer-art"><ChristmasSanta sleigh={settings.santa === 'sleigh'}/></div></div>
          </div>
        {/if}
      </div>
    {/if}
  </div>
{/if}
{#if layer === 'snow' && settings.snow && count > 0 && visible && snowMotion !== 'static'}
  <div class="christmas-snow" data-motion={snowMotion} aria-hidden="true">
    {#each Array.from({length: count}, (_, i) => i) as i}
      <span class="christmas-flake" class:crystal={i%3===0} style:--flake-x={`${christmasSnowX(i)}%`} style:--flake-size={`${i%3===0 ? 10+i%4 : 5+i%4}px`} style:--flake-duration={`${7+i%5}s`} style:--flake-delay={`${(i%7)* -1.1}s`} style:--flake-drift={`${i%2===0 ? 12+i%5*3 : -12-i%5*3}px`}></span>
    {/each}
  </div>
{/if}
<style>
  .christmas-ribbon{display:flex;flex-direction:column;align-items:stretch;gap:0;min-width:0;pointer-events:none;overflow:hidden;padding:3px 12px;border:1px solid color-mix(in srgb,#6bb896 38%,var(--border));border-radius:12px;background:radial-gradient(ellipse at 50% 0%,rgba(106,171,140,.19),transparent 75%),linear-gradient(90deg,var(--card),var(--input),var(--card));box-shadow:inset 0 1px rgba(245,221,159,.16)}
  .christmas-ribbon.compact-ribbon{padding:1px 12px;border-color:color-mix(in srgb,#6bb896 20%,var(--border));background:linear-gradient(90deg,transparent,color-mix(in srgb,#6bb896 7%,var(--card)),transparent);box-shadow:none}
  .compact-ribbon .christmas-stage{height:40px}
  .compact-ribbon .christmas-tree{width:37px;height:38px}
  .compact-ribbon .christmas-flyer-art{height:38px;width:min(158px,94%)}
  .compact-ribbon[data-motion="static"] .christmas-flight-track{flex:0 1 168px}
  .christmas-garland{display:block;width:100%;height:44px;min-width:0;flex:none}
  .christmas-stage{display:flex;align-items:center;justify-content:center;gap:8px;min-width:0;height:54px;overflow:hidden}
  .christmas-tree{width:48px;height:50px;flex:none}
  .christmas-flight-track{position:relative;flex:1;min-width:0;height:100%;overflow:hidden}
  .christmas-flyer{width:100%;height:100%;display:flex;align-items:center;justify-content:center}
  .christmas-flyer-art{width:min(196px,94%);height:50px;flex:none}
  .christmas-flight-track[data-santa="santa"] .christmas-flyer-art{width:49px;max-width:94%}
  .christmas-flight-track[data-santa-motion="brief"] .christmas-flyer{animation:gd-santa-arrive 6s ease-out 1 both}
  .christmas-flight-track[data-santa-motion="continuous"] .christmas-flyer{animation:gd-santa-flight 34s linear infinite}
  @keyframes gd-santa-arrive{0%{transform:translate(-100%,3px);opacity:0}15%{opacity:1}55%{transform:translate(-25%,-3px)}100%{transform:translate(0,0);opacity:1}}
  @keyframes gd-santa-flight{0%{transform:translate(0,0);opacity:1}9%{transform:translate(45%,-3px);opacity:1}18%{transform:translate(100%,0);opacity:0}19%,65%{transform:translate(-100%,2px);opacity:0}76%{transform:translate(-65%,-3px);opacity:1}90%{transform:translate(-20%,2px);opacity:1}100%{transform:translate(0,0);opacity:1}}
  .christmas-snow{position:fixed;inset:0;z-index:211;pointer-events:none;overflow:hidden;contain:strict}
  .christmas-flake{position:absolute;left:var(--flake-x);top:-12px;width:var(--flake-size);height:var(--flake-size);border-radius:50%;background:#eef7ff;border:1px solid #7899b1;opacity:0;animation:christmas-fall var(--flake-duration) linear var(--flake-delay) 2 both}
  .christmas-flake.crystal{background:radial-gradient(circle at center,color-mix(in srgb,var(--gd-snow-crystal,#eaf7ff) 65%,white) 0 18%,var(--gd-snow-crystal,#eaf7ff) 44%);border:0;border-radius:0;clip-path:polygon(45% 0,55% 0,55% 39%,89% 19%,95% 28%,60% 50%,95% 72%,89% 81%,55% 61%,55% 100%,45% 100%,45% 61%,11% 81%,5% 72%,40% 50%,5% 28%,11% 19%,45% 39%)}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="alternate"] .christmas-bulb-phase{animation:christmas-glow var(--garland-duration,6s) ease-in-out var(--bulb-delay) infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="breathe"] .christmas-bulb-phase{animation:gd-garland-breathe var(--garland-duration,7s) ease-in-out infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="chase"] .christmas-bulb-phase{animation:gd-garland-chase var(--garland-duration,4s) ease-in-out var(--bulb-delay) infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase{animation:gd-garland-wave-0 var(--garland-duration,8s) linear infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase[data-phase="1"]{animation-name:gd-garland-wave-1}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase[data-phase="2"]{animation-name:gd-garland-wave-2}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase[data-phase="3"]{animation-name:gd-garland-wave-3}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="twinkle"] .christmas-bulb-phase{animation:gd-garland-twinkle var(--garland-duration,7.2s) ease-in-out var(--bulb-delay) infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase{animation:gd-garland-mixed-0 var(--garland-duration,24s) ease-in-out infinite}
  @keyframes gd-garland-breathe{0%,100%{opacity:.42}50%{opacity:1}}
  @keyframes gd-garland-chase{0%,100%{opacity:.48}25%{opacity:1}50%{opacity:.48}}
  @keyframes gd-garland-wave-0{0%,100%{opacity:1}16.667%,83.333%{opacity:.45}50%{opacity:.45}}
  @keyframes gd-garland-wave-1{0%,33.333%,66.667%,100%{opacity:.45}16.667%,83.333%{opacity:1}}
  @keyframes gd-garland-wave-2{0%,16.667%,50%,83.333%,100%{opacity:.45}33.333%,66.667%{opacity:1}}
  @keyframes gd-garland-wave-3{0%,33.333%,66.667%,100%{opacity:.45}50%{opacity:1}}
  @keyframes gd-garland-twinkle{0%,100%{opacity:.62}18%{opacity:1}36%{opacity:.65}64%{opacity:.65}78%{opacity:1}90%{opacity:.62}}
  @keyframes gd-garland-mixed-0{0%,100%{opacity:.6}16.667%{opacity:1}33.333%{opacity:.6}37.5%{opacity:.48}40.625%{opacity:1}43.75%{opacity:.48}66.667%{opacity:.6}75%{opacity:1}87.5%{opacity:0.6}}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase[data-phase="1"]{animation-name:gd-garland-mixed-1}
  @keyframes gd-garland-mixed-1{0%,100%{opacity:.6}16.667%{opacity:1}33.333%{opacity:.6}43.75%{opacity:.48}46.875%{opacity:1}50.0%{opacity:.48}66.667%{opacity:.6}75%{opacity:0.6}87.5%{opacity:1}}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase[data-phase="2"]{animation-name:gd-garland-mixed-2}
  @keyframes gd-garland-mixed-2{0%,100%{opacity:.6}16.667%{opacity:1}33.333%{opacity:.6}50.0%{opacity:.48}53.125%{opacity:1}56.25%{opacity:.48}66.667%{opacity:.6}75%{opacity:1}87.5%{opacity:0.6}}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase[data-phase="3"]{animation-name:gd-garland-mixed-3}
  @keyframes gd-garland-mixed-3{0%,100%{opacity:.6}16.667%{opacity:1}33.333%{opacity:.6}56.25%{opacity:.48}59.375%{opacity:1}62.5%{opacity:.48}66.667%{opacity:.6}75%{opacity:0.6}87.5%{opacity:1}}
  .christmas-snow[data-motion="continuous"] .christmas-flake{animation-iteration-count:infinite}
  @keyframes christmas-fall{0%{transform:translate(0,-12px);opacity:0}12%{opacity:.88}85%{opacity:.76}100%{transform:translate(var(--flake-drift,22px),calc(100vh + 20px));opacity:0}}
  .christmas-ribbon[data-motion="brief"] .christmas-star,.christmas-ribbon[data-motion="brief"] .christmas-ornament{animation:christmas-glow 2.8s ease-in-out 4 both}
  .christmas-ribbon[data-motion="continuous"] .christmas-star,.christmas-ribbon[data-motion="continuous"] .christmas-ornament{animation:christmas-glow 2.8s ease-in-out infinite}
  @keyframes christmas-glow{0%,100%{opacity:.68}50%{opacity:1}}
  @media(max-width:480px){.christmas-ribbon{padding-inline:5px}.christmas-tree{width:38px;height:38px}.christmas-stage{height:43px;gap:4px}.christmas-flyer-art{height:40px;width:min(154px,94%)}}
  @media(prefers-reduced-motion:reduce){.christmas-flake{display:none;animation:none}.christmas-bulb-phase,.christmas-star,.christmas-ornament,.christmas-flyer{animation:none!important;opacity:1}}
  @media(forced-colors:active){.christmas-ribbon,.christmas-snow{display:none!important}.christmas-flake,.christmas-bulb-phase,.christmas-star,.christmas-ornament,.christmas-flyer{animation:none!important}}
</style>
