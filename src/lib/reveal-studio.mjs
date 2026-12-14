// Static bilingual catalogue metadata; no timers, no storage, no renderer.
export const REVEAL_EN = Object.freeze({
 confettis:'Confetti',feuxArtifice:'Fireworks',etincelles:'Sparks',eclairOrage:'Thunderbolt',sakura:'Cherry blossoms',ondeChoc:'Shock wave',etoilesFilantes:'Shooting stars',bulles:'Bubbles',encreDispersee:'Ink dispersion',neige:'Snow',automne:'Autumn',printemps:'Spring',vent:'Wind',pluie:'Rain',arcEnCiel:'Rainbow',laser:'Lasers',pixelExplosion:'Pixel explosion',vagueOnde:'Concentric waves',spirale:'Spiral',coeurs:'Hearts',fumee:'Smoke',eclatsDeVerre:'Glass shards',supernova:'Supernova',matrice:'Code rain',bulleSavon:'Soap bubbles',poussiereEtoiles:'Stardust',feuilleMorte:'Falling leaves',aurore:'Northern lights',kaleidoscope:'Kaleidoscope',impulsion:'Pulse',trouNoir:'Black hole',eclatPrisme:'Prism burst',nueeInsectes:'Swarm',vortexEncre:'Ink vortex',grelons:'Hail',braises:'Embers',feuArtificeMulti:'Grand finale',ondeGravite:'Gravity wave',confettisCanon:'Confetti cannons',meteores:'Meteor shower',bullesIrisees:'Iridescent bubbles',eclairsChaine:'Chain lightning',pereNoel:'Santa Claus',cadeauxNoel:'Christmas gifts',noel:'Christmas — snow, Santa and gifts',
});
export const FAMILY_EN=Object.freeze(['🎉 Celebration','⚡ Energy','🌌 Cosmos','🍃 Nature','💧 Fluids','🎨 Abstract','🎄 Christmas']);
const normalize = value => String(value).normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().trim();
// Compile once per query; no label normalization for an empty filter.
export function compileStudioSearch(query) {
 const terms=normalize(query).split(/\s+/).filter(Boolean);
 if (!terms.length) return () => true;
 return (...labels) => {
  const text=normalize(labels.join(' '));
  return terms.every(term=>text.includes(term));
 };
}
export function matchesReveal(query,...labels) {
 return compileStudioSearch(query)(...labels);
}

// Browse the filtered catalogue without mutating it or selecting an effect implicitly.
export function adjacentReveal(ids, current, direction) {
 if (!ids.length || (direction !== -1 && direction !== 1)) return null;
 const index = ids.indexOf(current);
 if (index < 0) return direction === 1 ? ids[0] : ids[ids.length - 1];
 if (ids.length === 1) return null;
 return ids[(index + direction + ids.length) % ids.length];
}

// Q13 — same catalogue vocabulary for draw styles, independent of stored preferences.
export const DRAW_EN = Object.freeze({roue:'Roulette wheel',bandeau:'Scrolling banner',des:'Slot machine',chenillard:'Chasing lights',cartes:'Cascading cards',vague:'Equalizer wave',radar:'Radar',pendule:'Pendulum',cascade:'Tile cascade',flip:'Card flip',rideau:'Theatre curtain',typewriter:'Typewriter',domino:'Dominoes',spirale:'Spiral',pulsation:'Pulse',faisceau:'Sweeping beam',ascenseur:'Elevator',machine:'Token machine',neon:'Neon sign',coffre:'Treasure chest'});
export const DRAW_FAMILY_EN = Object.freeze(['🎰 Chance & casino','📜 Scrolling','🎬 Stagecraft','🌀 Motion','🧩 Objects']);

// Hand-authored 24×24 line glyphs: static catalogue symbols, not animated previews.
export const REVEAL_GLYPHS = Object.freeze({
 confettis:'M4 5l3 2M14 3v3M20 6l-2 2M4 14l3-1M11 10l2 3M17 15l3 2M8 20l2-3',
 feuxArtifice:'M12 12V3M12 12l7-7M12 12h9M12 12l7 7M12 12v9M12 12l-7 7M12 12H3M12 12L5 5',
 etincelles:'M12 3l2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5Z',
 eclairOrage:'M13 2L5 13h7l-1 9 8-12h-7z',
 sakura:'M12 12C3 10 5 3 10 6c2-7 7-3 6 2 7-1 8 6 2 7 3 6-4 9-6 3-4 5-9 0-5-4Z',
 ondeChoc:'M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18M12 7a5 5 0 1 0 0 10 5 5 0 1 0 0-10M11 12h2',
 etoilesFilantes:'M3 19L13 9M6 22l6-6M17 2l1.5 4.5L23 8l-4.5 1.5L17 14l-1.5-4.5L11 8l4.5-1.5Z',
 bulles:'M8 4a5 5 0 1 0 0 10A5 5 0 1 0 8 4M17 12a4 4 0 1 0 0 8 4 4 0 1 0 0-8',
 encreDispersee:'M12 3c-3 5-8 9-8 13a8 5 0 0 0 16 0c0-4-5-8-8-13M2 5l3 2M19 4l3-2',
 neige:'M12 2v20M3.3 7l17.4 10M3.3 17 20.7 7M9 4l3 3 3-3M9 20l3-3 3 3M4 10l4-1-1-4M20 14l-4 1 1 4M4 14l4 1-1 4M20 10l-4-1 1-4',
 automne:'M4 20C3 11 8 5 20 4c1 10-4 16-14 15M4 21l12-12M10 15l-1-5M10 15l6 1',
 printemps:'M12 21v-9M12 13C4 15 3 9 3 6c6 0 9 2 9 7M12 13c8 2 9-4 9-7-6 0-9 2-9 7',
 vent:'M3 7h13q5 0 3-4M2 12h18q4 0 2 4M3 17h10q4 0 2 4',
 pluie:'M4 4h16M6 8l-2 5M12 8l-2 5M18 8l-2 5M9 16l-2 5M15 16l-2 5',
 arcEnCiel:'M2 20V14a10 10 0 0 1 20 0v6M6 20v-6a6 6 0 0 1 12 0v6M10 20v-6a2 2 0 0 1 4 0v6',
 laser:'M2 18L22 6M2 14l20-4M2 22L22 2',
 pixelExplosion:'M3 3h4v4H3ZM17 4h3v3h-3ZM9 9h6v6H9ZM4 17h4v4H4ZM18 17h3v3h-3Z',
 vagueOnde:'M2 7q5-6 10 0t10 0M2 12q5-6 10 0t10 0M2 17q5-6 10 0t10 0',
 spirale:'M12 12a2 2 0 1 1 2-2 4 4 0 1 1-4 4 6 6 0 1 1 6-6 8 8 0 1 1-8 8',
 coeurs:'M12 21 3.5 12C-2 6 6 1 12 8c6-7 14-2 8.5 4Z',
 fumee:'M7 21c-6-4 6-6 0-10S6 3 9 3M12 21c-5-4 6-6 0-10s0-6 3-8M17 21c-5-4 5-6 0-10',
 eclatsDeVerre:'M3 3l8 3-3 7ZM14 2l7 7-8 2ZM3 17l8-3 1 7ZM16 14l6 1-4 7Z',
 supernova:'M12 2l2 7 8 3-8 2-2 8-2-8-8-2 8-3Z M4 4l2 2M20 4l-2 2M4 20l2-2M20 20l-2-2',
 matrice:'M4 3v5M4 12v9M8 3v2M8 9v8M12 5v10M12 19v2M16 3v9M16 16v5M20 5v4M20 13v6',
 bulleSavon:'M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18M7 10q0-4 4-4M16 17l2-2',
 poussiereEtoiles:'M3 5h.2M9 3h.2M18 5h.2M5 12h.2M13 10h.2M21 13h.2M8 19h.2M16 20h.2M18 8l1 2 2 1-2 1-1 2-1-2-2-1 2-1Z',
 feuilleMorte:'M12 3c6 2 8 7 5 12-4 6-10 4-11-2-1-5 2-9 6-10ZM7 21l6-12M9 15l-3-4M10 16l6-1',
 aurore:'M2 6q6-5 10 0t10 0M2 11q6-7 10 0t10 0M2 16q6-9 10 0t10 0M5 20l1-4M17 20l1-4',
 kaleidoscope:'M12 2l10 10-10 10L2 12ZM12 2v20M2 12h20M6 6l12 12M18 6 6 18',
 impulsion:'M2 12h5l2-7 4 14 2-7h7',
 trouNoir:'M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8M2 16c3-8 14-13 20-8 1 5-13 12-20 8Z',
 eclatPrisme:'M12 3 3 20h18ZM2 9l8 4M15 12l7-4M16 15l6-1',
 nueeInsectes:'M7 9v6M3 7l4 4 4-4M3 17l4-4 4 4M18 5v5M15 3l3 4 3-4M18 15v6M14 14l4 4 4-4',
 vortexEncre:'M12 3c10 0 10 15 0 15-6 0-6-8 0-8 3 0 3 4 0 4M12 21C1 21 0 6 8 5',
 grelons:'M5 3l3 3-3 3-3-3ZM16 5l4 4-4 4-4-4ZM9 14l4 4-4 4-4-4Z',
 braises:'M12 22c-7-1-8-7-3-11-1 5 4 4 4-3 4 2 8 6 6 10-1 3-4 4-7 4ZM5 4l1 3M17 2l-1 3',
 feuArtificeMulti:'M7 8V2M7 8l5-4M7 8l-5-4M7 8l5 4M7 8l-5 4M17 16v-6M17 16l5-4M17 16l-5-4M17 16l5 4M17 16l-5 4M17 16v6',
 ondeGravite:'M2 5q5 0 10 3t10 3M2 10q5 0 10 3t10 3M2 15q5 0 10 3t10 3',
 confettisCanon:'M3 21l4-13 9 9ZM9 5l2-3M14 7l4-4M18 11l4-1M15 2v2M21 5v2',
 meteores:'M3 3l8 8M7 2l7 7M13 3l8 8M9 13l-4 5 4 4 5-4ZM19 13l-3 4 3 4 3-4Z',
 bullesIrisees:'M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20M5 5q7 12 14 14M3 11q6-1 10-8M11 21q4-7 10-9',
 eclairsChaine:'M3 3l6 5-3 4 8 3-2 6 9-9-6-3 2-7',
 pereNoel:'M4 10h16M5 10l3-7h8l4 7M4 12v4l8 6 8-6v-4M8 13h.2M16 13h.2M9 17q3 2 6 0',
 cadeauxNoel:'M3 9h18v12H3ZM2 6h20v3H2ZM12 6v15M12 6C4 6 5 0 9 2l3 4c8 0 7-6 3-4Z',
 noel:'M12 2 6 10h3l-5 7h16l-5-7h3ZM12 17v4M3 5v4M1 7h4M21 3v4M19 5h4',
});

/** Labels must not claim persistence while the renderer write is pending or failed. */
export function studioSaveLabel(status, langue) {
  const labels = { idle: ["Actif", "Active"], saving: ["Enregistrement…", "Saving…"], saved: ["Enregistré", "Saved"], error: ["Non enregistré", "Not saved"] };
  return (labels[status] ?? labels.idle)[langue === "en" ? 1 : 0];
}

// Q31 — one static, semantic glyph per draw style; reused in the test stage.
export const DRAW_GLYPHS = Object.freeze({
 roue:'M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18M12 3v18M3 12h18M6 6l12 12M6 18 18 6',
 bandeau:'M3 4h18v16H3ZM6 8h12M6 12h8M6 16h10M18 11l2 2-2 2',
 des:'M3 5h18v14H3ZM6 8h3v8H6ZM11 8h3v8h-3ZM16 8h2v8h-2Z',
 chenillard:'M3 8h4v4H3ZM10 8h4v4h-4ZM17 8h4v4h-4ZM4 17h15l-3-3M19 17l-3 3',
 cartes:'M3 7l10-4 5 12-10 4ZM10 7h11v14H10ZM13 11h5M13 15h5',
 vague:'M3 14v-4M7 17V7M11 21V3M15 17V7M19 14v-4',
 radar:'M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18M12 7a5 5 0 1 0 0 10 5 5 0 1 0 0-10M12 12l7-7M15 13h.2',
 pendule:'M3 4h18M12 4l5 11M17 15a3 3 0 1 0 0 6 3 3 0 1 0 0-6M5 17q4 5 8 4',
 cascade:'M3 3h7v7H3ZM13 8h8v8h-8ZM3 14h7v7H3ZM11 4l2 2M11 18l3 2',
 flip:'M4 5h7v14H4ZM13 5l7 3v8l-7 3ZM7 9h1M7 15h1M10 3q7-3 12 3',
 rideau:'M3 3h18M4 5v15l5-3 3-10 3 10 5 3V5M7 5l2 12M17 5l-2 12',
 typewriter:'M5 3h14v8H5ZM3 12h18l1 7H2ZM6 15h2M11 15h2M16 15h2M8 18h8',
 domino:'M3 3h8v18H3ZM13 3h8v18h-8ZM3 12h8M13 12h8M6 7h.2M8 16h.2M16 7h.2M18 16h.2',
 spirale:'M12 12a2 2 0 1 1 2-2 4 4 0 1 1-4 4 6 6 0 1 1 6-6 8 8 0 1 1-8 8',
 pulsation:'M2 12h5l2-7 4 14 2-7h7',
 faisceau:'M3 19 12 4l9 15ZM7 19l5-9 5 9M12 2v2',
 ascenseur:'M5 3h14v18H5ZM9 8l3-3 3 3M9 16l3 3 3-3M12 9v6',
 machine:'M4 3h16v18H4ZM7 6h10v6H7ZM9 16h6M10 18h4M16 9h.2',
 neon:'M3 5h18v14H3ZM6 15V9l4 6V9M13 9h5M13 12h4M13 15h5',
 coffre:'M3 10h18v11H3ZM3 10V7q0-4 4-4h10q4 0 4 4v3M10 10h4v5h-4ZM6 17h12',
});
