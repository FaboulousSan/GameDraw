<script lang="ts">
  let { sleigh }: { sleigh: boolean } = $props();
</script>
<!-- Decorative, original vector art. No filters, bitmap assets or animated nodes. -->
<svg class="christmas-santa-art" viewBox={sleigh ? '0 0 270 70' : '0 0 72 70'} fill="none" aria-hidden="true" focusable="false">
  {#snippet santa()}
    <!-- Boots and coat, belt and mittens. -->
    <path d="M22 51v11h-8v5h17V51M40 51v11h9v5H32V51" fill="#25343e" stroke="#14222b" stroke-width="1.3" stroke-linejoin="round"/>
    <path d="M18 29Q13 33 11 43L18 47 23 38 22 54Q32 61 45 54L44 36 51 39 55 31 48 26Z" fill="#bc3948" stroke="#842b39" stroke-width="1.4" stroke-linejoin="round"/>
    <path d="M25 35 23 51 29 55V37" fill="#e16a71" opacity=".8"/>
    <path d="M11 43 18 47 16 51 9 47Z M50 38 54 30 58 32 54 41Z" fill="#f5ebd8"/>
    <path d="M55 29q3-6 7-3l1 5-5 5-4-3Z" fill="#b93545" stroke="#842b39" stroke-width="1.1"/>
    <path d="M22 48Q33 51 45 48L45 53Q33 57 22 53Z" fill="#24343d"/>
    <rect x="30" y="48.8" width="7" height="5" rx="1" stroke="#f2cb76" stroke-width="1.8"/>
    <path d="M21 54Q33 59 46 54L45 58Q33 63 22 58Z" fill="#f9f0df"/>
    <!-- Hat, face, full beard and warm highlights. -->
    <path d="M18 16Q17 5 31 4 41 2 49 12L57 16 50 21 41 12 23 19Z" fill="#c64350" stroke="#842b39" stroke-width="1.3"/>
    <path d="M23 13Q26 6 36 6" stroke="#ed7f83" stroke-width="2" stroke-linecap="round"/>
    <circle cx="56" cy="17" r="5" fill="#fff5e3" stroke="#d7cdbb"/>
    <path d="M19 15Q32 12 43 17L45 22Q32 19 18 23Z" fill="#fff5e3" stroke="#d7cdbb" stroke-width="1"/>
    <path d="M21 22Q33 19 42 23L42 30Q38 36 31 35 21 33 21 22Z" fill="#f1bd9a"/>
    <path d="M20 26Q19 37 26 39L31 43 39 38Q46 35 43 26L37 30 32 28 27 30Z" fill="#fff4e3" stroke="#d7cdbb" stroke-width="1.1"/>
    <path d="M26 34Q31 37 37 34M29 39l3 2 3-2" stroke="#d2c7b6" stroke-width="1" stroke-linecap="round"/>
    <circle cx="26.8" cy="25" r="1.2" fill="#30333b"/><circle cx="36" cy="25" r="1.2" fill="#30333b"/>
    <circle cx="31.5" cy="28" r="2.3" fill="#dd8d86"/>
    <path d="M31 33q2 2 4 0" stroke="#a25956" stroke-width="1.1" stroke-linecap="round"/>
  {/snippet}
  {#snippet reindeer(x: number, y: number)}
    <g transform={`translate(${x} ${y})`} stroke-linejoin="round" stroke-linecap="round">
      <path d="M5 21 0 17 2 25" fill="#bd885b" stroke="#70482f" stroke-width="1.5"/>
      <path d="M5 21Q14 15 33 21L39 13 46 15 45 24 35 31Q21 37 7 29Z" fill="#b78051" stroke="#70482f" stroke-width="1.5"/>
      <path d="M10 23Q20 19 30 24L27 29Q16 32 10 27Z" fill="#d5a676"/>
      <path d="M11 29 5 39 12 39 19 32M28 31 36 39 43 39 36 27" stroke="#70482f" stroke-width="3.5"/>
      <path d="M7 39h5m29 0h3" stroke="#302b2a" stroke-width="3.5"/>
      <path d="M37 18 38 8 46 5 54 9 57 14 53 18 45 17 41 23Z" fill="#c48e60" stroke="#70482f" stroke-width="1.3"/>
      <path d="M41 8 36 3 43 5M47 6 50 1 51 6" fill="#d5a676" stroke="#70482f" stroke-width="1.3"/>
      <path d="M40 5 37-1 35-5M37-1 31-2M48 4 49-3 54-7M49-3 45-6" stroke="#e1c49b" stroke-width="1.7"/>
      <circle cx="49" cy="10" r="1.3" fill="#252b32"/><circle cx="56" cy="14" r="2.1" fill="#cb4a50"/>
      <path d="M38 18 44 22" stroke="#a73743" stroke-width="3"/><circle cx="43" cy="22" r="2" fill="#eac66d"/>
    </g>
  {/snippet}
  {#if sleigh}
    <!-- Golden runners, upholstered sleigh, presents and harness. -->
    <path d="M7 59H105q14 0 15-10M15 64h92q15 0 19-9" stroke="#d9ad54" stroke-width="2.6" stroke-linecap="round"/>
    <path d="M22 50v9M88 51v9" stroke="#d9ad54" stroke-width="2.8"/>
    <path d="M9 35Q13 45 28 44H83Q99 44 109 30L113 36Q105 52 90 55H26Q11 53 9 35Z" fill="#a73245" stroke="#792b38" stroke-width="1.5"/>
    <path d="M15 43Q29 49 85 48 100 48 109 36" stroke="#f1cc7d" stroke-width="2"/>
    <rect x="13" y="26" width="21" height="19" rx="3" fill="#387960" stroke="#245742"/>
    <path d="M24 26v19M13 33h21" stroke="#f1cb75" stroke-width="2"/>
    <rect x="31" y="31" width="17" height="14" rx="2" fill="#50779a" stroke="#345570"/>
    <path d="M39 31v14M31 36h17" stroke="#f8d68b" stroke-width="2"/>
    <path d="M24 26q-10-9-9-3t9 3q11-9 10-3t-10 3" stroke="#f1cb75" stroke-width="1.2"/>
    <g transform="translate(40 -1) scale(.8)">{@render santa()}</g>
    <path d="M55 44Q80 47 94 43L90 53H55Z" fill="#a73245" stroke="#792b38" stroke-width="1"/><path d="M56 44Q77 48 94 43" stroke="#f1cc7d" stroke-width="1.7" stroke-linecap="round"/>
    <path d="M82 28Q110 36 150 29T226 24" stroke="#d9ad54" stroke-width="1.4"/>
    {@render reindeer(126,19)}
    {@render reindeer(202,11)}
    <path d="M9 15h12M15 9v12M108 12h8M112 8v8M186 5h6M189 2v6" stroke="#f2d89b" stroke-width="1.1" stroke-linecap="round" opacity=".85"/>
  {:else}
    <g transform="translate(3 0)">{@render santa()}</g>
  {/if}
</svg>
<style>
  .christmas-santa-art{display:block;width:100%;height:100%;overflow:visible}
</style>
