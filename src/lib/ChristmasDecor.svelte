<script lang="ts">
  import ChristmasSanta from './ChristmasSanta.svelte';
  import { christmasSnowCount, christmasSnowFlake, christmasSnowBank, christmasGarlandMotion, garlandPhases, garlandPalette, garlandOptics, garlandDuration, observeChristmasRibbon, observeGarlandWidth, garlandLayout, christmasSnowMotion, christmasSantaMotion, type ChristmasSettings } from './christmas';
  let { settings, profile, visible, layer }: { settings: ChristmasSettings; profile: unknown; visible: boolean; layer: 'ribbon' | 'snow' } = $props();
  let ribbonVisible = $state(false);
  let garlandWidth = $state(320);
  const layout = $derived(garlandLayout(garlandWidth));
  const snowMotion = $derived(christmasSnowMotion(settings, profile, visible));
  const count = $derived(christmasSnowCount(profile));
  const bank = $derived(christmasSnowBank(settings, profile, visible));
  const flakes = $derived(Array.from({ length: count }, (_, i) => christmasSnowFlake(i)));
  const motion = $derived(profile === 'eco' ? 'static' : settings.motion);
  const santaMotion = $derived(christmasSantaMotion(settings, profile, visible && ribbonVisible));
  const garlandMotion = $derived(christmasGarlandMotion(settings, profile, visible && ribbonVisible));
  const observeMotion = $derived(visible && motion !== 'static' && (settings.tree || settings.santa !== 'off' || (settings.garland && settings.garlandAnimated)));
  // Keep SVG groups stable when visibility or accessibility stops motion.
  const phases = $derived(garlandPhases(settings.garlandPattern, true, settings.garlandSpeed, layout.count));
  const duration = $derived(garlandDuration(settings.garlandPattern, settings.garlandSpeed));
  const intensity = $derived(garlandOptics(settings.garlandIntensity, settings.garlandBrightness));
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
      <svg class="christmas-garland" data-garland-motion={garlandMotion} data-garland-pattern={settings.garlandPattern} style:--garland-duration={`${duration}s`} style:--garland-floor={`${intensity.animationFloor}`} use:measureGarland viewBox={`0 0 ${layout.width} 44`} preserveAspectRatio="xMinYMid meet" fill="none">
        <path d={layout.wire} stroke="#39765e" stroke-width="1.7" stroke-linecap="round" vector-effect="non-scaling-stroke"/>
        <path d={layout.wire} stroke="#8ac6a0" stroke-width=".45" stroke-opacity=".85" vector-effect="non-scaling-stroke"/>
        {#each layout.positions as x, i (i)}
          <path d={`M${x} 17v6`} stroke="#39765e" stroke-width="1.4"/>
          <rect x={x-3.5} y="20" width="7" height="5.5" rx="1.5" fill="#39765e" stroke="#a0c9af" stroke-width=".45"/>
        {/each}
        {#each phases as group (group.phase)}
          <g class="christmas-bulb-phase" data-phase={group.phase} style:--bulb-delay={`${group.delay}s`}>
          {#each group.bulbs as i (i)}
          {@const color = bulbs[i % bulbs.length]}
          <g class="christmas-bulb" opacity={intensity.core} transform={`translate(${layout.positions[i]} 31) scale(1.38)`}>
            <ellipse cx="0" cy="0" rx={layout.haloRx} ry={8.1 * intensity.haloScale} fill={color} opacity={intensity.visualHalo}/>
            <path d="M-2.7 -4.7Q-5 -2 -4.4 1.7Q-3.8 5.1 0 5.1Q3.8 5.1 4.4 1.7Q5 -2 2.7 -4.7Z" fill={color} stroke="#263b32" stroke-opacity=".28" stroke-width=".6"/>
            <path d="M-3 2Q0 5.4 3 2M-2.4 -3.1Q0 -4.4 2.4 -3.1M2.8 -1.6Q3.5 -.2 3.1 .7" stroke="#fff4da" stroke-opacity=".62" stroke-linecap="round" stroke-width=".65" fill="none"/>
            <ellipse cx="-1.3" cy="-1.6" rx={intensity.highlightRx} ry={intensity.highlightRy} fill="white" opacity={intensity.highlightOpacity} transform="rotate(16 -1.3 -1.6)"/>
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
  <div class="christmas-snow" data-motion={snowMotion} class:with-bank={bank !== 'off'} aria-hidden="true">
    {#each flakes as flake, i (i)}
      <span class="christmas-flake" class:crystal={flake.crystal}
        style:--flake-x={`${flake.x}%`} style:--flake-size={`${flake.size}px`} style:--flake-duration={`${flake.duration}s`}
        style:--flake-delay={`${flake.delay}s`} style:--flake-drift={`${flake.drift}px`} style:--flake-sway={`${flake.sway}px`}
        style:--flake-opacity={flake.opacity} style:--flake-blur={`${flake.blur}px`} style:--flake-landing={`${flake.landing}px`}
        style:--flake-scale={flake.scale} style:--flake-spin={`${flake.spin}deg`}></span>
    {/each}
  </div>
{/if}
{#if layer === 'snow' && bank !== 'off'}
  <div class="christmas-snowbank" data-bank={bank} aria-hidden="true">
    <svg viewBox="0 0 640 30" preserveAspectRatio="none" width="100%" height="100%" fill="none">
      <defs>
        <linearGradient id="gd-winter-snow-fill" x1="0%" y1="0%" x2="0%" y2="100%" gradientUnits="objectBoundingBox">
          <stop offset="0" stop-color="#fdfeff"/><stop offset=".24" stop-color="#f3faff"/><stop offset=".65" stop-color="#dcecf9"/><stop offset="1" stop-color="#a7bfd6"/>
        </linearGradient>
        <linearGradient id="gd-winter-snow-shade" x1="0%" y1="0%" x2="0%" y2="100%" gradientUnits="objectBoundingBox">
          <stop offset="0" stop-color="#c9dcec" stop-opacity="0"/><stop offset="1" stop-color="#97aec1" stop-opacity=".46"/>
        </linearGradient>
      </defs>
      <path class="snow-drift snow-base" d="M0 24C41 23 66 25 101 24S171 25 211 23S289 25 332 24S414 25 458 23S530 25 579 24S617 24 640 23V30H0Z" fill="#dbe9f3" opacity=".82"/>
      <g class="snow-drift drift-one">
        <path d="M0 20C13 18 21 14 35 15C50 16 58 10 72 11C89 12 97 19 111 20C128 22 145 19 160 20C177 21 190 24 204 26V30H0Z" fill="url(#gd-winter-snow-fill)"/>
        <path d="M5 19C20 18 33 15 48 16S74 12 90 14S116 18 132 18" stroke="#fff" stroke-width=".8" stroke-opacity=".9"/>
        <path d="M18 23h2m22-2h1m18 2h2m28 1h2m34 0h1" stroke="#95b3c7" stroke-width=".8" stroke-linecap="round" opacity=".5"/>
      </g>
      <g class="snow-drift drift-two">
        <path d="M122 27C140 24 157 22 171 19C184 17 195 12 209 13C227 14 237 10 252 11C271 12 280 18 294 20C306 21 319 22 336 27V30H122V27Z" fill="url(#gd-winter-snow-fill)"/>
        <path d="M157 20C177 17 194 15 209 15S239 12 256 14S281 18 292 19" stroke="#fff" stroke-width=".75" stroke-opacity=".82"/>
        <path d="M149 21C169 28 187 29 202 27C221 24 241 24 260 28C273 29 293 29 308 28" fill="url(#gd-winter-snow-shade)" opacity=".55"/>
      </g>
      <g class="snow-drift drift-three">
        <path d="M258 27C278 24 295 19 314 20C332 20 340 15 355 14C369 14 378 7 395 8C416 9 425 15 442 15C458 15 470 19 487 21C501 23 511 24 526 27V30H258V27Z" fill="url(#gd-winter-snow-fill)"/>
        <path d="M306 19C327 18 342 13 357 12C371 12 384 8 396 9C411 9 427 13 439 15" stroke="#fff" stroke-width=".9" stroke-opacity=".88"/>
        <path d="M346 22h2m23-6h1m24 1h2m12 3h1m19 1h2" stroke="#8faabd" stroke-width=".85" stroke-linecap="round" opacity=".54"/>
      </g>
      <g class="snow-drift drift-four">
        <path d="M428 27C447 24 463 25 481 21C499 18 514 17 529 14C543 11 559 13 571 16C590 19 604 16 618 17C626 18 633 18 640 18V30H428V27Z" fill="url(#gd-winter-snow-fill)"/>
        <path d="M485 21C502 20 517 16 533 15S562 17 578 19S603 19 616 18" stroke="#fff" stroke-width=".8" stroke-opacity=".82"/>
      </g>
      <g class="snow-drift drift-five">
        <path d="M63 27C82 24 96 24 110 21S136 21 151 24L168 27ZM286 27C304 24 319 23 334 24S353 25 367 27ZM468 27C483 24 498 24 511 22S535 24 552 27Z" fill="#f9fdff" opacity=".95"/>
        <path d="M0 27Q35 24 61 27T125 27T193 28T275 27T351 27T443 27T548 26T640 27V30H0Z" fill="#eaf6ff" opacity=".72"/>
        <path d="M22 26h3m12 1h1m83-3h2m64 3h4m44-2h1m59 3h2m109-4h3m23 2h2m61-2h1m63 3h3m14-2h1m49 2h3" stroke="#fff" stroke-linecap="round" stroke-width="1.2"/>
        <path d="M73 25C85 23 98 23 110 22M299 25C312 23 324 23 338 24M478 25C490 23 504 23 516 22" stroke="#ffffff" stroke-width=".85" stroke-linecap="round" stroke-opacity=".78"/>
      </g>
    </svg>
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
  .christmas-snowbank{position:fixed;inset:auto 0 0;height:30px;z-index:210;pointer-events:none;overflow:hidden;contain:strict;transform-origin:bottom;}
  .snow-drift{transform-box:fill-box;transform-origin:50% 100%}
  .christmas-snowbank[data-bank="settle"] .snow-drift{animation:gd-snow-deposit 12s cubic-bezier(.18,.72,.22,1) var(--deposit-delay,0s) 1 both}
  .drift-one{--deposit-delay:1.4s}.drift-two{--deposit-delay:6.6s}.drift-three{--deposit-delay:4.1s}.drift-four{--deposit-delay:8.8s}.drift-five{--deposit-delay:12.2s}
  @keyframes gd-snow-deposit{0%{transform:translateY(20px) scaleY(.74);opacity:0}26%{transform:translateY(13px) scaleY(.88);opacity:.52}62%{transform:translateY(4px) scaleY(.97);opacity:.9}100%{transform:translateY(0) scaleY(1);opacity:1}}
  @media(prefers-reduced-motion:reduce){.christmas-snowbank,.christmas-snowbank .snow-drift{animation:none!important;transform:none!important}}
  @media(forced-colors:active){.christmas-snowbank{display:none!important}}
  .christmas-flake{position:absolute;left:var(--flake-x);top:-12px;width:var(--flake-size);height:var(--flake-size);border-radius:50%;background:radial-gradient(circle at 32% 30%,#ffffff 0 18%,#eef7ff 42%,#d7e8f5 100%);border:.5px solid color-mix(in srgb,#7a99b1 72%,white);opacity:0;box-shadow:0 0 calc(var(--flake-size) * .42) rgba(255,255,255,.42);transform:translate3d(0,-12px,0) scale(var(--flake-scale,1)) rotate(0deg);animation:christmas-fall var(--flake-duration) linear var(--flake-delay) 2 both}
  .christmas-flake:not(.crystal):nth-child(4n+2){background:radial-gradient(circle,#fff 8%,#edf6ffc9 38%,#cedff300 70%);border-color:transparent;box-shadow:none}
  .christmas-flake.crystal{background:radial-gradient(circle at center,color-mix(in srgb,var(--gd-snow-crystal,#eaf7ff) 58%,white) 0 18%,var(--gd-snow-crystal,#eaf7ff) 44%,#d6e8f4 100%);border:0;border-radius:0;clip-path:polygon(45% 0,55% 0,55% 39%,89% 19%,95% 28%,60% 50%,95% 72%,89% 81%,55% 61%,55% 100%,45% 100%,45% 61%,11% 81%,5% 72%,40% 50%,5% 28%,11% 19%,45% 39%)}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="alternate"] .christmas-bulb-phase{animation:gd-garland-alternate var(--garland-duration,6s) ease-in-out var(--bulb-delay) infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="breathe"] .christmas-bulb-phase{animation:gd-garland-breathe var(--garland-duration,7s) ease-in-out infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="chase"] .christmas-bulb-phase{animation:gd-garland-chase var(--garland-duration,4s) ease-in-out var(--bulb-delay) infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase{animation:gd-garland-wave-0 var(--garland-duration,8s) linear infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase[data-phase="1"]{animation-name:gd-garland-wave-1}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase[data-phase="2"]{animation-name:gd-garland-wave-2}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="wave"] .christmas-bulb-phase[data-phase="3"]{animation-name:gd-garland-wave-3}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="twinkle"] .christmas-bulb-phase{animation:gd-garland-twinkle var(--garland-duration,7.2s) ease-in-out var(--bulb-delay) infinite}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase{animation:gd-garland-mixed-0 var(--garland-duration,24s) ease-in-out infinite}
  @keyframes gd-garland-alternate{0%,18%,82%,100%{opacity:max(.12,var(--garland-floor,0))}32%,68%{opacity:1}}
  @keyframes gd-garland-breathe{0%,100%{opacity:max(.24,var(--garland-floor,0))}50%{opacity:1}}
  @keyframes gd-garland-chase{0%,100%{opacity:max(.13,var(--garland-floor,0))}25%{opacity:1}50%{opacity:max(.13,var(--garland-floor,0))}}
  @keyframes gd-garland-wave-0{0%,100%{opacity:1}16.667%,83.333%{opacity:max(.16,var(--garland-floor,0))}50%{opacity:max(.16,var(--garland-floor,0))}}
  @keyframes gd-garland-wave-1{0%,33.333%,66.667%,100%{opacity:max(.16,var(--garland-floor,0))}16.667%,83.333%{opacity:1}}
  @keyframes gd-garland-wave-2{0%,16.667%,50%,83.333%,100%{opacity:max(.16,var(--garland-floor,0))}33.333%,66.667%{opacity:1}}
  @keyframes gd-garland-wave-3{0%,33.333%,66.667%,100%{opacity:max(.16,var(--garland-floor,0))}50%{opacity:1}}
  @keyframes gd-garland-twinkle{0%,100%{opacity:max(.19,var(--garland-floor,0))}18%{opacity:1}36%{opacity:max(.23,var(--garland-floor,0))}64%{opacity:max(.23,var(--garland-floor,0))}78%{opacity:1}90%{opacity:max(.19,var(--garland-floor,0))}}
  @keyframes gd-garland-mixed-0{0%,100%{opacity:max(.18,var(--garland-floor,0))}16.667%{opacity:1}33.333%{opacity:max(.18,var(--garland-floor,0))}37.5%{opacity:max(.13,var(--garland-floor,0))}40.625%{opacity:1}43.75%{opacity:max(.13,var(--garland-floor,0))}66.667%{opacity:max(.18,var(--garland-floor,0))}75%{opacity:1}87.5%{opacity:max(.18,var(--garland-floor,0))}}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase[data-phase="1"]{animation-name:gd-garland-mixed-1}
  @keyframes gd-garland-mixed-1{0%,100%{opacity:max(.18,var(--garland-floor,0))}16.667%{opacity:1}33.333%{opacity:max(.18,var(--garland-floor,0))}43.75%{opacity:max(.13,var(--garland-floor,0))}46.875%{opacity:1}50.0%{opacity:max(.13,var(--garland-floor,0))}66.667%{opacity:max(.18,var(--garland-floor,0))}75%{opacity:max(.18,var(--garland-floor,0))}87.5%{opacity:1}}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase[data-phase="2"]{animation-name:gd-garland-mixed-2}
  @keyframes gd-garland-mixed-2{0%,100%{opacity:max(.18,var(--garland-floor,0))}16.667%{opacity:1}33.333%{opacity:max(.18,var(--garland-floor,0))}50.0%{opacity:max(.13,var(--garland-floor,0))}53.125%{opacity:1}56.25%{opacity:max(.13,var(--garland-floor,0))}66.667%{opacity:max(.18,var(--garland-floor,0))}75%{opacity:1}87.5%{opacity:max(.18,var(--garland-floor,0))}}
  .christmas-garland[data-garland-motion="continuous"][data-garland-pattern="mixed"] .christmas-bulb-phase[data-phase="3"]{animation-name:gd-garland-mixed-3}
  @keyframes gd-garland-mixed-3{0%,100%{opacity:max(.18,var(--garland-floor,0))}16.667%{opacity:1}33.333%{opacity:max(.18,var(--garland-floor,0))}56.25%{opacity:max(.13,var(--garland-floor,0))}59.375%{opacity:1}62.5%{opacity:max(.13,var(--garland-floor,0))}66.667%{opacity:max(.18,var(--garland-floor,0))}75%{opacity:max(.18,var(--garland-floor,0))}87.5%{opacity:1}}
  .christmas-snow[data-motion="continuous"] .christmas-flake{animation-iteration-count:infinite}
  .christmas-snow.with-bank{--snow-landing-offset:5px}
  @keyframes christmas-fall{0%{transform:translate3d(0,-12px,0) scale(var(--flake-scale,1)) rotate(0deg);opacity:0}10%{opacity:var(--flake-opacity,.82)}30%{transform:translate3d(calc(var(--flake-drift,22px) * .32 + var(--flake-sway,0px)),28vh,0) scale(var(--flake-scale,1)) rotate(calc(var(--flake-spin,0deg) * .35))}58%{transform:translate3d(calc(var(--flake-drift,22px) * -.12 - var(--flake-sway,0px)),58vh,0) scale(var(--flake-scale,1)) rotate(calc(var(--flake-spin,0deg) * .68));opacity:var(--flake-opacity,.82)}82%{transform:translate3d(calc(var(--flake-drift,22px) * .72 + var(--flake-sway,0px)),84vh,0) scale(var(--flake-scale,1)) rotate(calc(var(--flake-spin,0deg) * .9));opacity:calc(var(--flake-opacity,.82) * .92)}96%{opacity:calc(var(--flake-opacity,.82) * .79)}100%{transform:translate3d(var(--flake-drift,22px),calc(100vh + 12px - var(--snow-landing-offset,-8px) - var(--flake-landing,4px) - var(--flake-size,3px)),0) scale(var(--flake-scale,1)) rotate(var(--flake-spin,0deg));opacity:0}}
  .christmas-ribbon[data-motion="brief"] .christmas-star,.christmas-ribbon[data-motion="brief"] .christmas-ornament{animation:christmas-glow 2.8s ease-in-out 4 both}
  .christmas-ribbon[data-motion="continuous"] .christmas-star,.christmas-ribbon[data-motion="continuous"] .christmas-ornament{animation:christmas-glow 2.8s ease-in-out infinite}
  @keyframes christmas-glow{0%,100%{opacity:.68}50%{opacity:1}}
  @media(max-width:480px){.christmas-ribbon{padding-inline:5px}.christmas-tree{width:38px;height:38px}.christmas-stage{height:43px;gap:4px}.christmas-flyer-art{height:40px;width:min(154px,94%)}.christmas-snowbank{height:26px}}
  @media(prefers-reduced-motion:reduce){.christmas-flake{display:none;animation:none}.christmas-bulb-phase,.christmas-star,.christmas-ornament,.christmas-flyer{animation:none!important;opacity:1}}
  @media(forced-colors:active){.christmas-ribbon,.christmas-snow{display:none!important}.christmas-flake,.christmas-bulb-phase,.christmas-star,.christmas-ornament,.christmas-flyer{animation:none!important}}
</style>
