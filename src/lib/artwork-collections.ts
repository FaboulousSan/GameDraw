/** M06A — pure artwork domain. No filesystem, IPC, network or runtime activation.
 * Do not persist through the legacy Rust Game struct until the schema is wired.
 */
export type ArtworkOrigin = { provider: 'legacy' | 'local' | 'steam' | 'steamgriddb' | 'rawg' | 'igdb'; reference: string | null };
export type Artwork = {
  id: string; path: string; origin: ArtworkOrigin;
  sha256: string | null; width: number | null; height: number | null;
  format: string | null; availability: 'unknown' | 'present' | 'missing';
};
export type ArtworkCollection = { version: 1; primaryId: string | null; items: Artwork[] };
export type LegacyArtworkGame = { id: string; cover?: string | null; steamGridArtworkId?: string; steamAppId?: number; artworkCollection?: unknown };
const own = (o: object, key: string) => Object.hasOwn(o, key);
const text = (v: unknown): v is string => typeof v === 'string' && v.trim().length > 0 && !v.includes('\0');
const obj = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const providers = ['legacy','local','steam','steamgriddb','rawg','igdb'];
const dimension = (v: unknown) => v === null || (typeof v === 'number' && Number.isSafeInteger(v) && v > 0);
const keys = (v: Record<string, unknown>, allowed: string[]) => Object.keys(v).every(k => allowed.includes(k));
function isArtwork(v: unknown): v is Artwork {
  return obj(v) && keys(v,['id','path','origin','sha256','width','height','format','availability']) && text(v.id) && text(v.path) &&
    obj(v.origin) && keys(v.origin,['provider','reference']) && typeof v.origin.provider === 'string' && providers.includes(v.origin.provider) &&
    (v.origin.reference === null || text(v.origin.reference)) &&
    (v.sha256 === null || (typeof v.sha256 === 'string' && /^[a-f0-9]{64}$/.test(v.sha256))) &&
    dimension(v.width) && dimension(v.height) && (v.format === null || text(v.format)) &&
    (v.availability === 'unknown' || v.availability === 'present' || v.availability === 'missing');
}
export function readArtworkCollection(v: unknown): ArtworkCollection {
  if (!obj(v) || !keys(v,['version','primaryId','items']) || v.version !== 1 || !Array.isArray(v.items) || !v.items.every(isArtwork)) throw new Error('Unsupported or invalid artwork collection');
  const ids = new Set<string>(); const hashes = new Set<string>();
  for (const item of v.items as Artwork[]) {
    if (ids.has(item.id) || (item.sha256 !== null && hashes.has(item.sha256))) throw new Error('Duplicate artwork identity');
    ids.add(item.id); if(item.sha256 !== null) hashes.add(item.sha256);
  }
  if (v.primaryId !== null && (typeof v.primaryId !== 'string' || !ids.has(v.primaryId))) throw new Error('Invalid primary artwork');
  return v as unknown as ArtworkCollection;
}
/** Legacy ID is scoped to the game, deterministic, and never uses a mutable path. */
export function migrateArtwork(game: LegacyArtworkGame): ArtworkCollection {
  if (own(game,'artworkCollection')) return readArtworkCollection(game.artworkCollection);
  if (game.cover === null || game.cover === undefined || game.cover === '') return {version:1,primaryId:null,items:[]};
  if (!text(game.id) || !text(game.cover)) throw new Error('Invalid legacy artwork');
  const reference = text(game.steamGridArtworkId) ? game.steamGridArtworkId : null;
  const item: Artwork = {id:'legacy:'+game.id,path:game.cover,origin:{provider:reference ? 'steamgriddb' : 'legacy',reference},sha256:null,width:null,height:null,format:null,availability:'unknown'};
  return {version:1,primaryId:item.id,items:[item]};
}
/** Caller must provide verified metadata from the managed native file store. */
export function addArtwork(collection: ArtworkCollection, item: Artwork): ArtworkCollection {
  const c = readArtworkCollection(collection);
  if (!isArtwork(item) || item.sha256 === null || item.availability !== 'present') throw new Error('Verified artwork required');
  if (!/^(?:[A-Za-z]:[\\/]|\/)/.test(item.path) || item.path.startsWith('//') || item.path.startsWith('\\\\')) throw new Error('Managed absolute local path required');
  if (c.items.some(x=>x.id===item.id && (x.sha256 !== item.sha256 || x.path !== item.path))) throw new Error('Conflicting artwork identity');
  if (c.items.some(x=>x.sha256===item.sha256)) return c;
  if (c.items.some(x=>x.path===item.path)) throw new Error('Artwork path already referenced; verify existing item');
  if (c.items.some(x=>x.id===item.id)) throw new Error('Conflicting artwork identity');
  return {version:1,primaryId:c.primaryId ?? item.id,items:[...c.items,{...item,origin:{...item.origin}}]};
}
export function selectPrimary(collection: ArtworkCollection, id: string | null): ArtworkCollection {
  const c=readArtworkCollection(collection);
  if(id!==null && !c.items.some(x=>x.id===id)) throw new Error('Unknown artwork');
  return c.primaryId===id ? c : {...c,primaryId:id};
}
/** Projection for existing library/draw/backlog consumers, without mutating input. */
export function projectPrimary<T extends LegacyArtworkGame>(game: T, collection: ArtworkCollection): T & {artworkCollection: ArtworkCollection} {
  const c=readArtworkCollection(collection), primary=c.items.find(x=>x.id===c.primaryId);
  const result={...game,cover:primary?.path??null,artworkCollection:c};
  if(primary?.origin.provider==='steamgriddb' && primary.origin.reference!==null) result.steamGridArtworkId=primary.origin.reference;
  else delete result.steamGridArtworkId;
  return result;
}
/** Read-only availability report, keyed by ID; never silently substitutes primary. */
export function reportArtwork(collection: ArtworkCollection, availability: ReadonlyMap<string, Artwork['availability']>): ArtworkCollection {
  const c=readArtworkCollection(collection);
  return readArtworkCollection({...c,items:c.items.map(item=>({...item,availability:availability.get(item.id)??item.availability}))});
}
/** Entire library planned before a caller is allowed to commit. No writes or migration side effects. */
export function planArtworkMigration<T extends LegacyArtworkGame>(games: readonly T[]): {games: (T & {artworkCollection: ArtworkCollection})[]; migrated: number} {
  const ids=new Set<string>(); let migrated=0;
  const planned=games.map(game=>{
    if(!text(game.id)||ids.has(game.id)) throw new Error('Invalid or duplicate game identity');
    ids.add(game.id);
    const c=migrateArtwork(game);
    if(own(game,'artworkCollection')) {
      const p=projectPrimary(game,c);
      if(c.primaryId!==null ? ((game.cover??null)!==p.cover || (text(game.steamGridArtworkId)?game.steamGridArtworkId:undefined)!==p.steamGridArtworkId) : Boolean(game.cover)) throw new Error('Legacy projection conflict');
      return {...game,artworkCollection:c};
    }
    migrated++;
    // Preserve all legacy fields (even orphan provenance) until a deliberate primary change.
    return {...game,artworkCollection:c};
  });
  return {games:planned,migrated};
}

/** Enrich a migrated image with verified metadata; duplicates need explicit resolution. */
export function enrichArtwork(collection: ArtworkCollection, verified: Artwork): ArtworkCollection {
  const c=readArtworkCollection(collection);
  if (!isArtwork(verified) || verified.sha256===null || verified.availability!=='present') throw new Error('Verified artwork required');
  const item=c.items.find(x=>x.id===verified.id);
  if (!item || item.path!==verified.path) throw new Error('Artwork identity or path changed');
  if (item.sha256!==null && item.sha256!==verified.sha256) throw new Error('Artwork content changed');
  if (c.items.some(x=>x.id!==item.id && x.sha256===verified.sha256)) throw new Error('Duplicate artwork needs explicit resolution');
  return readArtworkCollection({...c,items:c.items.map(x=>x.id===item.id?{...x,sha256:verified.sha256,width:verified.width,height:verified.height,format:verified.format,availability:'present'}:x)});
}
