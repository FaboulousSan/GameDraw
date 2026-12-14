// Les 20 styles d'animation de tirage — manipulation DOM directe dans un
// conteneur fourni par l'appelant (pas des composants Svelte : ce sont des
// séquences impératives courtes, portées telles quelles depuis la maquette
// validée). Chaque fonction résout une fois la durée écoulée.

export type AnimationStyleName =
  | "roue" | "bandeau" | "des" | "chenillard" | "cartes" | "vague"
  | "radar" | "pendule" | "cascade" | "flip" | "rideau"
  | "typewriter" | "domino" | "spirale" | "pulsation" | "faisceau"
  | "ascenseur" | "machine" | "neon" | "coffre";

export const ANIMATION_STYLE_LABELS: Record<AnimationStyleName, string> = {
  roue: "Roue de roulette", bandeau: "Bandeau défilant", des: "Machine à sous",
  chenillard: "Chenillard lumineux", cartes: "Cartes en cascade", vague: "Vague (égaliseur)",
  radar: "Radar", pendule: "Pendule", cascade: "Cascade de tuiles", flip: "Carte qui se retourne",
  rideau: "Rideau de théâtre", typewriter: "Machine à écrire", domino: "Dominos",
  spirale: "Spirale", pulsation: "Pulsation", faisceau: "Faisceau balayant",
  ascenseur: "Ascenseur", machine: "Machine à jetons", neon: "Enseigne néon", coffre: "Coffre au trésor",
};
// Regroupement par FAMILLE visuelle — une liste de 20 vignettes à plat est
// illisible ; groupées, on trouve d'un coup d'œil "le genre" qu'on cherche.
export const ANIMATION_FAMILLES: { titre: string; styles: AnimationStyleName[] }[] = [
  { titre: "🎰 Hasard & casino", styles: ["roue", "des", "cartes", "machine"] },
  { titre: "📜 Défilement", styles: ["bandeau", "ascenseur", "chenillard", "faisceau"] },
  { titre: "🎬 Mise en scène", styles: ["rideau", "coffre", "flip", "typewriter"] },
  { titre: "🌀 Mouvement", styles: ["spirale", "pendule", "vague", "pulsation"] },
  { titre: "🧩 Objets", styles: ["domino", "cascade", "radar", "neon"] },
];

export const ANIMATION_STYLE_ORDER: AnimationStyleName[] = [
  "roue", "bandeau", "des", "chenillard", "cartes", "vague",
  "radar", "pendule", "cascade", "flip", "rideau",
  "typewriter", "domino", "spirale", "pulsation", "faisceau",
  "ascenseur", "machine", "neon", "coffre",
];

// Each draw owns its timers. Cancelling rejects pending waits so loops cannot
// continue writing to detached DOM. No global timer monkey-patching.
const CANCELLED = Symbol("animation cancelled");
class AnimationScope {
  private stopped = false;
  private waits = new Map<number, (reason: unknown) => void>();
  private intervals = new Set<number>();
  private observer: MutationObserver | undefined;
  private media = typeof window.matchMedia === "function" ? window.matchMedia("(prefers-reduced-motion: reduce)") : undefined;
  private forced = typeof window.matchMedia === "function" ? window.matchMedia("(forced-colors: active)") : undefined;
  private watchdog: number | undefined;
  private check = () => {
    if (!this.container.isConnected || document.hidden || this.media?.matches || this.forced?.matches) this.cancel();
  };
  constructor(private container: HTMLElement, duration: number) {
    try {
      document.addEventListener("visibilitychange", this.check);
      this.media?.addEventListener("change", this.check);
      this.forced?.addEventListener("change", this.check);
      this.observer = new MutationObserver(this.check);
      this.observer.observe(document.documentElement, { childList: true, subtree: true });
      this.watchdog = window.setTimeout(() => this.cancel(), Math.min(60000, duration + 4000));
      this.check();
    } catch (error) {
      this.cancel();
      throw error;
    }
  }
  get cancelled() { return this.stopped; }
  sleep(ms: number): Promise<void> {
    if (this.stopped) return Promise.reject(CANCELLED);
    return new Promise((resolve, reject) => {
      const id = window.setTimeout(() => { this.waits.delete(id); resolve(); }, Math.max(0, ms));
      this.waits.set(id, reject);
    });
  }
  interval(fn: () => void, ms: number) {
    if (this.stopped) throw CANCELLED;
    const id = window.setInterval(() => {
      if (this.stopped) return;
      try { fn(); } catch (error) { console.warn("Animation de tirage interrompue", error); this.cancel(); }
    }, ms);
    this.intervals.add(id); return id;
  }
  clearInterval(id: number) { window.clearInterval(id); this.intervals.delete(id); }
  cancel() {
    if (this.stopped) return;
    this.stopped = true;
    for (const [id, reject] of this.waits) { window.clearTimeout(id); reject(CANCELLED); }
    this.waits.clear();
    for (const id of this.intervals) window.clearInterval(id);
    this.intervals.clear();
    if (this.watchdog !== undefined) window.clearTimeout(this.watchdog);
    this.observer?.disconnect();
    document.removeEventListener("visibilitychange", this.check);
    this.media?.removeEventListener("change", this.check);
    this.forced?.removeEventListener("change", this.check);
  }
}
const activeScopes = new WeakMap<HTMLElement, AnimationScope>();
function clear(container: HTMLElement) {
  container.querySelectorAll(".anim-node").forEach((n) => n.remove());
}
function mount(container: HTMLElement, el: HTMLElement) {
  el.classList.add("anim-node");
  container.appendChild(el);
  return el;
}

async function roue(container: HTMLElement, scope: AnimationScope, duration: number) {
  const wrap = mount(container, document.createElement("div"));
  wrap.className = "wheel-wrap anim-node";
  wrap.innerHTML = `<div class="wheel-pointer"></div><div class="wheel"></div><div class="wheel-hub">🎲</div>`;
  const wheel = wrap.querySelector(".wheel") as HTMLElement;
  const turns = 4 + Math.random() * 3;
  const finalAngle = turns * 360 + Math.random() * 360;
  wheel.style.transition = `transform ${duration}ms cubic-bezier(.12,.71,.24,1)`;
  await scope.sleep(30);
  wheel.style.transform = `rotate(${finalAngle}deg)`;
  await scope.sleep(duration);
}

async function bandeau(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const viewport = mount(container, document.createElement("div"));
  viewport.className = "bandeau-viewport anim-node";
  const list = document.createElement("div");
  list.className = "bandeau-list";
  const itemH = 44; // Same fixed height as CSS; no drift on long lists.
  const noms = [...sample, winner];
  noms.forEach((n) => {
    const it = document.createElement("div");
    it.className = "bandeau-item";
    it.textContent = n;
    list.appendChild(it);
  });
  viewport.appendChild(list);
  list.style.transform = "translateY(0)";
  await scope.sleep(30);
  list.style.transition = `transform ${duration}ms cubic-bezier(.1,.85,.25,1)`;
  list.style.transform = `translateY(-${(noms.length - 1) * itemH}px)`;
  await scope.sleep(duration);
}

async function des(container: HTMLElement, scope: AnimationScope, duration: number) {
  const row = mount(container, document.createElement("div"));
  row.className = "des-row anim-node";
  const faces = ["⚀", "⚁", "⚂", "⚃", "⚄", "⚅"];
  const dice = [0, 1, 2].map(() => {
    const d = document.createElement("div");
    d.className = "de";
    d.textContent = "⚀";
    row.appendChild(d);
    return d;
  });
  const stopTimes = [duration * 0.5, duration * 0.75, duration];
  const intervals = dice.map((d) => scope.interval(() => (d.textContent = faces[Math.floor(Math.random() * 6)]), 80));
  await Promise.all(
    dice.map((d, i) =>
      scope.sleep(stopTimes[i]).then(() => {
        scope.clearInterval(intervals[i]);
        d.textContent = faces[Math.floor(Math.random() * 6)];
        d.classList.add("de-stop");
      })
    )
  );
  await scope.sleep(240); // Final dice highlight.
}

async function chenillard(container: HTMLElement, scope: AnimationScope, duration: number) {
  const row = mount(container, document.createElement("div"));
  row.className = "chenillard-row anim-node";
  const n = 12;
  const dots = Array.from({ length: n }, () => {
    const d = document.createElement("div");
    d.className = "dot";
    row.appendChild(d);
    return d;
  });
  let pos = 0, elapsed = 0, delay = 45;
  const growth = 1.12;
  while (elapsed < duration) {
    dots.forEach((d, i) => d.classList.toggle("on", i === pos));
    await scope.sleep(delay);
    elapsed += delay;
    pos = (pos + 1) % n;
    delay = Math.min(delay * growth, 260);
  }
  dots.forEach((d, i) => d.classList.toggle("on", i === pos));
}

async function cartes(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const row = mount(container, document.createElement("div"));
  row.className = "cartes-row anim-node";
  const cards = Array.from({ length: 5 }, () => {
    const c = document.createElement("div");
    c.className = "carte";
    c.textContent = "?";
    row.appendChild(c);
    return c;
  });
  const stopTimes = [0.3, 0.5, 0.68, 0.84, 1].map((f) => f * duration);
  const rand = () => sample[Math.floor(Math.random() * sample.length)] ?? winner;
  const intervals = cards.map((c) => scope.interval(() => (c.textContent = rand()), 90));
  await Promise.all(
    cards.map((c, i) =>
      scope.sleep(stopTimes[i]).then(() => {
        scope.clearInterval(intervals[i]);
        c.textContent = i === cards.length - 1 ? winner : rand();
        c.classList.add("stopped");
        if (i === cards.length - 1) c.classList.add("gagnante");
      })
    )
  );
  await scope.sleep(240); // Winning card highlight.
}

async function vague(container: HTMLElement, scope: AnimationScope, duration: number) {
  const row = mount(container, document.createElement("div"));
  row.className = "vague-row anim-node";
  const bars = Array.from({ length: 10 }, () => {
    const b = document.createElement("div");
    b.className = "barre-vague";
    b.style.transform = "scaleY(.16)";
    row.appendChild(b);
    return b;
  });
  let elapsed = 0;
  const step = 60;
  while (elapsed < duration) {
    bars.forEach((b) => (b.style.transform = `scaleY(${0.13 + Math.random() * 0.87})`));
    await scope.sleep(step);
    elapsed += step;
  }
  bars.forEach((b) => (b.style.transform = `scaleY(${0.13 + Math.random() * 0.87})`));
}

async function radar(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "radar-scene anim-node";
  scene.innerHTML = `<div class="radar-sweep"></div><div class="radar-reticle" aria-hidden="true"></div><div class="radar-nom">?</div>`;
  const sweep = scene.querySelector(".radar-sweep") as HTMLElement;
  const label = scene.querySelector(".radar-nom") as HTMLElement;
  const noms = [...sample, winner];
  let elapsed = 0, delay = 90;
  const growth = 1.14;
  let i = 0;
  while (elapsed < duration) {
    label.textContent = noms[i % noms.length];
    i++;
    const step = Math.min(delay, duration - elapsed);
    sweep.style.transition = `transform ${step}ms linear`;
    sweep.style.transform = `rotate(${i * 137}deg)`;
    await scope.sleep(step);
    elapsed += step;
    delay = Math.min(delay * growth, 420);
  }
  label.textContent = winner;
  label.title = winner;
  scene.classList.add("precision-settled");
}

async function pendule(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "pendule-scene anim-node";
  scene.innerHTML = `<div class="pendule-tige"></div><div class="pendule-nom">?</div>`;
  const tige = scene.querySelector(".pendule-tige") as HTMLElement;
  const label = scene.querySelector(".pendule-nom") as HTMLElement;
  const noms = [...sample, winner];
  const oscillations = 7;
  const settle = Math.min(240, duration * 0.22);
  const pas = (duration - settle) / oscillations;
  for (let i = 0; i < oscillations; i++) {
    const amplitude = 55 * (1 - i / oscillations);
    const angle = i % 2 === 0 ? amplitude : -amplitude;
    label.textContent = noms[i % noms.length];
    tige.style.transition = `transform ${pas}ms ease-in-out`;
    tige.style.transform = `rotate(${angle}deg)`;
    await scope.sleep(pas);
  }
  tige.style.transition = `transform ${settle}ms ease-out`;
  tige.style.transform = "rotate(0deg)";
  label.textContent = winner;
  label.title = winner;
  await scope.sleep(settle);
  scene.classList.add("precision-settled");
}

async function cascade(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const row = mount(container, document.createElement("div"));
  row.className = "cascade-row anim-node";
  const noms = [...sample.slice(0, 3), winner];
  const pas = duration / noms.length;
  for (const nom of noms) {
    const tuile = document.createElement("div");
    tuile.className = "tuile-cascade";
    tuile.textContent = nom;
    tuile.title = nom;
    tuile.style.transitionDuration = `${Math.min(200, pas * 0.7)}ms`;
    row.appendChild(tuile);
    const initial = Math.min(20, pas * 0.2);
    await scope.sleep(initial);
    tuile.classList.add("posee");
    await scope.sleep(pas - initial);
  }
  row.querySelectorAll(".tuile-cascade").forEach((t, i, all) => {
    t.classList.toggle("gagnante", i === all.length - 1);
  });
  row.classList.add("precision-settled");
}

async function flip(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "flip-scene anim-node";
  scene.innerHTML = `<div class="flip-carte"><span class="flip-texte flip-front">?</span><span class="flip-texte flip-back"></span></div>`;
  const carte = scene.querySelector(".flip-carte") as HTMLElement;
  const faces = Array.from(scene.querySelectorAll<HTMLElement>(".flip-texte"));
  const noms = [...sample, winner];
  let elapsed = 0, delay = 100, turn = 0;
  while (elapsed < duration) {
    const step = Math.min(delay, duration - elapsed);
    turn++;
    faces[turn % 2].textContent = elapsed + step >= duration ? winner : noms[(turn - 1) % noms.length];
    carte.style.transition = `transform ${step}ms ease-in-out`;
    carte.style.transform = `rotateY(${turn * 180}deg)`;
    await scope.sleep(step);
    elapsed += step;
    delay = Math.min(delay * 1.16, 380);
  }
  faces[turn % 2].textContent = winner;
  scene.classList.add("cinematic-settled");
  await scope.sleep(240);
}

async function rideau(container: HTMLElement, scope: AnimationScope, duration: number, winner: string) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "rideau-scene anim-node";
  scene.innerHTML = `
    <div class="rideau-nom"></div>
    <div class="rideau-panneau rideau-gauche"></div>
    <div class="rideau-panneau rideau-droite"></div>
  `;
  scene.querySelector(".rideau-nom")!.textContent = winner;
  const gauche = scene.querySelector(".rideau-gauche") as HTMLElement;
  const droite = scene.querySelector(".rideau-droite") as HTMLElement;
  const suspense = Math.max(duration - 500, 200);
  await scope.sleep(suspense);
  gauche.style.transition = droite.style.transition = "transform 500ms cubic-bezier(.4,0,.2,1)";
  gauche.style.transform = "translateX(-100%)";
  droite.style.transform = "translateX(100%)";
  await scope.sleep(500);
  scene.classList.add("cinematic-settled");
  await scope.sleep(240);
}

async function typewriter(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "typewriter-scene anim-node";
  scene.innerHTML = `<span class="typewriter-texte"></span><span class="typewriter-curseur">|</span>`;
  const texte = scene.querySelector(".typewriter-texte") as HTMLElement;
  const noms = [...sample.slice(0, 3), winner];
  const pasParNom = duration / noms.length;
  for (let n = 0; n < noms.length; n++) {
    const nom = noms[n];
    const estGagnant = n === noms.length - 1;
    const tempsFrappe = pasParNom * 0.6;
    const delaiParLettre = tempsFrappe / Math.max(nom.length, 1);
    texte.textContent = "";
    const glyphs = Array.from(nom);
    const stride = Math.max(1, Math.ceil(glyphs.length / 48));
    for (let i = stride; i < glyphs.length + stride; i += stride) {
      texte.textContent = glyphs.slice(0, i).join("");
      await scope.sleep(delaiParLettre * stride);
    }
    if (!estGagnant) {
      await scope.sleep(pasParNom * 0.15);
      const tempsEffacement = pasParNom * 0.25;
      const delaiEffacement = tempsEffacement / Math.max(nom.length, 1);
      for (let i = Math.max(0, glyphs.length - stride); glyphs.length && i >= 0; i -= stride) {
        texte.textContent = glyphs.slice(0, i).join("");
        await scope.sleep(delaiEffacement * stride);
        if (i === 0) break;
      }
      texte.textContent = "";
    }
  }
}

async function domino(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const row = mount(container, document.createElement("div"));
  row.className = "domino-row anim-node";
  const noms = [...sample.slice(0, 4), winner];
  const tuiles = noms.map((nom, i) => {
    const t = document.createElement("div");
    t.className = "domino-tuile";
    t.textContent = nom;
    t.title = nom;
    if (i === noms.length - 1) t.classList.add("gagnante");
    row.appendChild(t);
    return t;
  });
  const pas = duration / tuiles.length;
  for (const t of tuiles) {
    t.style.transitionDuration = `${Math.min(220, pas)}ms`;
    t.classList.add("tombe");
    await scope.sleep(pas);
  }
  row.classList.add("precision-settled");
}

async function spirale(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "spirale-scene anim-node";
  const noms = [...sample.slice(0, 5), winner];
  const items = noms.map((nom, i) => {
    const el = document.createElement("div");
    el.className = "spirale-item";
    el.textContent = nom;
    const angle = (i / noms.length) * Math.PI * 2;
    const rayon = 80;
    el.style.transform = `translate(${Math.cos(angle) * rayon}px, ${Math.sin(angle) * rayon}px) scale(1)`;
    scene.appendChild(el);
    return el;
  });
  await scope.sleep(30);
  const pas = duration / items.length;
  for (let i = 0; i < items.length; i++) {
    items.forEach((el, j) => {
      const estGagnant = j === items.length - 1;
      const converge = i >= j;
      el.style.transition = `transform ${pas}ms ease-in, opacity ${pas}ms ease-in`;
      if (converge && !estGagnant) {
        el.style.opacity = "0";
        el.style.transform += " scale(0.2)";
      } else if (estGagnant && i === items.length - 1) {
        el.style.transform = "translate(0, 0) scale(1.3)";
      }
    });
    await scope.sleep(pas);
  }
}

async function pulsation(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const scene = mount(container, document.createElement("div"));
  scene.className = "pulsation-scene anim-node";
  scene.innerHTML = `<div class="pulsation-cercle"><span class="pulsation-nom">?</span></div>`;
  const cercle = scene.querySelector(".pulsation-cercle") as HTMLElement;
  const label = scene.querySelector(".pulsation-nom") as HTMLElement;
  const noms = [...sample, winner];
  let elapsed = 0, delay = 140;
  const growth = 1.15;
  let i = 0;
  while (elapsed < duration) {
    label.textContent = noms[i % noms.length];
    i++;
    cercle.style.transition = `transform ${delay * 0.5}ms ease-out`;
    cercle.style.transform = "scale(1.18)";
    await scope.sleep(delay * 0.5);
    cercle.style.transform = "scale(1)";
    await scope.sleep(delay * 0.5);
    elapsed += delay;
    delay = Math.min(delay * growth, 460);
  }
  label.textContent = winner;
  cercle.style.transform = "scale(1.25)";
}

async function faisceau(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  const row = mount(container, document.createElement("div"));
  row.className = "faisceau-row anim-node";
  const noms = [...sample.slice(0, 4), winner];
  const items = noms.map((nom) => {
    const el = document.createElement("div");
    el.className = "faisceau-item";
    el.textContent = nom;
    row.appendChild(el);
    return el;
  });
  let elapsed = 0, delay = 110, pos = 0;
  const growth = 1.16;
  while (elapsed < duration) {
    items.forEach((el, i) => el.classList.toggle("eclaire", i === pos));
    await scope.sleep(delay);
    elapsed += delay;
    pos = (pos + 1) % items.length;
    delay = Math.min(delay * growth, 300);
  }
  items.forEach((el, i) => el.classList.toggle("eclaire", i === items.length - 1));
}


async function ascenseur(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  // Défilement vertical continu qui décélère, façon compteur mécanique.
  const scene = mount(container, document.createElement("div"));
  scene.className = "ascenseur-scene anim-node";
  const piste = document.createElement("div");
  piste.className = "ascenseur-piste";
  scene.appendChild(piste);

  const noms = [...sample, winner];
  // Assez d'éléments pour que le défilement paraisse continu.
  const suite = [...noms, ...noms, ...noms, winner];
  for (const n of suite) {
    const el = document.createElement("div");
    el.className = "ascenseur-item";
    el.textContent = n;
    piste.appendChild(el);
  }

  const hauteurItem = 34;
  const cible = (suite.length - 1) * hauteurItem;
  piste.style.transition = `transform ${duration}ms cubic-bezier(.16,.9,.3,1)`;
  await scope.sleep(20);
  piste.style.transform = `translateY(-${cible}px)`;
  await scope.sleep(duration);
}

async function machine(container: HTMLElement, scope: AnimationScope, duration: number, winner: string, sample: string[]) {
  // Jetons qui tombent dans une fente, le dernier est le gagnant.
  const scene = mount(container, document.createElement("div"));
  scene.className = "machine-scene anim-node";
  scene.innerHTML = `<div class="machine-slot" aria-hidden="true"></div><div class="machine-fente"><span class="machine-nom">?</span></div>`;
  const fente = scene.querySelector(".machine-fente") as HTMLElement;
  const label = scene.querySelector(".machine-nom") as HTMLElement;

  const noms = [...sample, winner];
  let elapsed = 0, delay = 95;
  let i = 0;
  while (elapsed < duration) {
    label.textContent = noms[i % noms.length];
    i++;
    fente.style.transition = "none";
    fente.style.transform = "translateY(-16px)";
    const step = Math.min(delay, duration - elapsed);
    const initial = Math.min(16, step * 0.2);
    await scope.sleep(initial);
    fente.style.transition = `transform ${(step - initial) * 0.7}ms cubic-bezier(.3,1.5,.5,1)`;
    fente.style.transform = "translateY(0)";
    await scope.sleep(step - initial);
    elapsed += step;
    delay = Math.min(delay * 1.15, 400);
  }
  label.textContent = winner;
  label.title = winner;
  scene.classList.add("precision-settled");
}

async function neon(container: HTMLElement, scope: AnimationScope, duration: number, winner: string) {
  // Lettres qui s'allument une à une, avec grésillement final.
  const scene = mount(container, document.createElement("div"));
  scene.className = "neon-scene anim-node";
  if (!winner) return;
  const glyphs = Array.from(winner);
  const stride = Math.max(1, Math.ceil(glyphs.length / 48));
  const groups = Array.from({ length: Math.ceil(glyphs.length / stride) }, (_, i) => glyphs.slice(i * stride, (i + 1) * stride).join(""));
  const lettres = groups.map((ch) => {
    const el = document.createElement("span");
    el.className = "neon-lettre";
    el.textContent = ch === " " ? "\u00a0" : ch;
    scene.appendChild(el);
    return el;
  });

  // Allumage progressif, puis reflet unique : pas de clignotement rapide.
  const pas = duration * 0.8 / Math.max(lettres.length, 1);
  for (const el of lettres) {
    el.classList.add("allumee");
    await scope.sleep(pas);
  }
  await scope.sleep(duration * 0.2);
  scene.classList.add("cinematic-settled");
  await scope.sleep(240);
}

async function coffre(container: HTMLElement, scope: AnimationScope, duration: number, winner: string) {
  // Coffre qui tremble puis s'ouvre sur le résultat.
  const scene = mount(container, document.createElement("div"));
  scene.className = "coffre-scene anim-node";
  scene.innerHTML = `
    <div class="coffre-objet" aria-hidden="true"><div class="coffre-lueur"></div><div class="coffre-couvercle"></div><div class="coffre-base"><i></i></div></div>
    <div class="coffre-nom"></div>
  `;
  const couvercle = scene.querySelector(".coffre-couvercle") as HTMLElement;
  const nom = scene.querySelector(".coffre-nom") as HTMLElement;
  nom.textContent = winner;

  const suspense = Math.max(duration - 450, 250);
  scene.classList.add("coffre-suspense");
  await scope.sleep(suspense);
  scene.classList.remove("coffre-suspense");
  scene.classList.add("cinematic-settled");
  couvercle.classList.add("ouvert");
  nom.classList.add("visible");
  await scope.sleep(450);
}

export interface PlayAnimationArgs {
  container: HTMLElement;
  duration: number;
  winner: string;
  /** Noms au hasard pour habiller bandeau/cartes (déjà fourni par sampleNames()). */
  sample: string[];
}

const recipes: Record<AnimationStyleName, (args: PlayAnimationArgs, scope: AnimationScope) => Promise<void>> = {
  roue: ({ container, duration }, scope) => roue(container, scope, duration),
  bandeau: ({ container, duration, winner, sample }, scope) => bandeau(container, scope, duration, winner, sample),
  des: ({ container, duration }, scope) => des(container, scope, duration),
  chenillard: ({ container, duration }, scope) => chenillard(container, scope, duration),
  cartes: ({ container, duration, winner, sample }, scope) => cartes(container, scope, duration, winner, sample),
  vague: ({ container, duration }, scope) => vague(container, scope, duration),
  radar: ({ container, duration, winner, sample }, scope) => radar(container, scope, duration, winner, sample),
  pendule: ({ container, duration, winner, sample }, scope) => pendule(container, scope, duration, winner, sample),
  cascade: ({ container, duration, winner, sample }, scope) => cascade(container, scope, duration, winner, sample),
  flip: ({ container, duration, winner, sample }, scope) => flip(container, scope, duration, winner, sample),
  rideau: ({ container, duration, winner }, scope) => rideau(container, scope, duration, winner),
  typewriter: ({ container, duration, winner, sample }, scope) => typewriter(container, scope, duration, winner, sample),
  domino: ({ container, duration, winner, sample }, scope) => domino(container, scope, duration, winner, sample),
  spirale: ({ container, duration, winner, sample }, scope) => spirale(container, scope, duration, winner, sample),
  pulsation: ({ container, duration, winner, sample }, scope) => pulsation(container, scope, duration, winner, sample),
  faisceau: ({ container, duration, winner, sample }, scope) => faisceau(container, scope, duration, winner, sample),
  ascenseur: ({ container, duration, winner, sample }, scope) => ascenseur(container, scope, duration, winner, sample),
  machine: ({ container, duration, winner, sample }, scope) => machine(container, scope, duration, winner, sample),
  neon: ({ container, duration, winner }, scope) => neon(container, scope, duration, winner),
  coffre: ({ container, duration, winner }, scope) => coffre(container, scope, duration, winner),
};

export const drawAnimations = Object.fromEntries(ANIMATION_STYLE_ORDER.map(style => [style, async (args: PlayAnimationArgs) => {
  const { container } = args;
  clearAnimationNodes(container);
  const duration = Number.isFinite(args.duration) ? Math.min(55000, Math.max(1, args.duration)) : 1000;
  const scope = new AnimationScope(container, duration);
  activeScopes.set(container, scope);
  let failed = false;
  try {
    if (!scope.cancelled) await recipes[style]({ ...args, duration }, scope);
  } catch (error) {
    if (error !== CANCELLED) { failed = true; throw error; }
  } finally {
    const cancelled = scope.cancelled;
    scope.cancel();
    if (activeScopes.get(container) === scope) {
      activeScopes.delete(container);
      if (cancelled || failed) clear(container);
      else container.querySelectorAll(".anim-node").forEach(node => node.classList.add("motion-settled"));
    }
  }
}])) as Record<AnimationStyleName, (args: PlayAnimationArgs) => Promise<void>>;

/** Retire tous les nœuds DOM injectés par une animation (à appeler avant
 * d'en rejouer une autre, et après la fin de celle en cours). */
export function clearAnimationNodes(container: HTMLElement) {
  activeScopes.get(container)?.cancel();
  activeScopes.delete(container);
  clear(container);
}
