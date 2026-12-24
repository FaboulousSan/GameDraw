import { planArtworkMigration, readArtworkCollection, type Artwork, type LegacyArtworkGame } from './artwork-collections.ts';

/** M06C preparation: portable artwork-only bundle, no IPC, ZIP parsing or writes.
 * The future native adapter must read managed files under the profile lease and enforce limits before allocation. */
export const ARTWORK_BUNDLE_LIMITS = Object.freeze({ games: 10000, references: 50000, assetBytes: 16 * 1024 * 1024, totalBytes: 128 * 1024 * 1024 });
type Asset = { sha256:string; bytes:number };
type Entry = Omit<Artwork,'path'|'availability'|'sha256'> & { sha256:string };
type Game = { libraryId:string; gameId:string; primaryId:string|null; items:Entry[] };
export type ArtworkManifest = { version:1; kind:'gamedraw-artwork'; games:Game[]; assets:Asset[] };
export type ArtworkBundle = {manifest:ArtworkManifest; files:Map<string,Uint8Array>};
export type ArtworkLibrary = {id:string; games:readonly LegacyArtworkGame[]};
const fail=(code:string):never=>{throw new Error(code);};
const record=(v:unknown):v is Record<string,unknown>=>v!==null&&typeof v==='object'&&!Array.isArray(v);
const exact=(v:Record<string,unknown>,keys:string[])=>Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const id=(v:unknown):v is string=>typeof v==='string'&&v.trim().length>0&&v.length<=1024&&!v.includes('\0');
const hash=(v:unknown):v is string=>typeof v==='string'&&/^[a-f0-9]{64}$/.test(v);
export function artworkAssetName(sha256:string):string { if(!hash(sha256))return fail('invalid-asset-hash');return `artwork/${sha256}`; }
async function sha(bytes:Uint8Array):Promise<string>{return Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',new Uint8Array(bytes).buffer)), b=>b.toString(16).padStart(2,'0')).join('');}
function validSize(n:unknown):n is number{return typeof n==='number'&&Number.isSafeInteger(n)&&n>0&&n<=ARTWORK_BUNDLE_LIMITS.assetBytes;}
function addSize(total:number,n:number):number{if(total+n>ARTWORK_BUNDLE_LIMITS.totalBytes)return fail('bundle-size-limit');return total+n;}

/** Validate hostile manifest structure before accessing asset bytes. No input paths are accepted. */
export function readArtworkManifest(raw:unknown):ArtworkManifest {
  if(!record(raw)||!exact(raw,['version','kind','games','assets'])||raw.version!==1||raw.kind!=='gamedraw-artwork'||!Array.isArray(raw.games)||!Array.isArray(raw.assets)||raw.games.length>ARTWORK_BUNDLE_LIMITS.games||raw.assets.length>ARTWORK_BUNDLE_LIMITS.references)return fail('invalid-manifest');
  const assets:Asset[]=[], hashes=new Map<string,number>(); let total=0;
  for(const a of raw.assets){
    if(!record(a)||!exact(a,['sha256','bytes'])||!hash(a.sha256)||!validSize(a.bytes)||hashes.has(a.sha256))return fail('invalid-asset');
    total=addSize(total,a.bytes);hashes.set(a.sha256,a.bytes);assets.push({sha256:a.sha256,bytes:a.bytes});
  }
  const games:Game[]=[], identities=new Set<string>(), used=new Set<string>();let refs=0;
  for(const g of raw.games){
    if(!record(g)||!exact(g,['libraryId','gameId','primaryId','items'])||!id(g.libraryId)||!id(g.gameId)||!Array.isArray(g.items))return fail('invalid-game');
    const key=JSON.stringify([g.libraryId,g.gameId]);if(identities.has(key))return fail('duplicate-game');identities.add(key);
    refs+=g.items.length;if(refs>ARTWORK_BUNDLE_LIMITS.references)return fail('reference-limit');
    const items:Entry[]=[];
    for(const a of g.items){
      if(!record(a)||!exact(a,['id','origin','sha256','width','height','format'])||!id(a.id)||!hash(a.sha256)||!hashes.has(a.sha256))return fail('invalid-reference');
      if(!record(a.origin)||(a.origin.reference!==null&&!id(a.origin.reference))||(a.format!==null&&!id(a.format)))return fail('invalid-metadata');
      // Reuse the collection domain's provenance, dimension and duplicate checks.
      items.push({id:a.id,origin:a.origin as Artwork['origin'],sha256:a.sha256,width:a.width as Artwork['width'],height:a.height as Artwork['height'],format:a.format as Artwork['format']});used.add(a.sha256);
    }
    const collection=readArtworkCollection({version:1,primaryId:g.primaryId,items:items.map(a=>({...a,path:artworkAssetName(a.sha256),availability:'present'}))});
    games.push({libraryId:g.libraryId,gameId:g.gameId,primaryId:collection.primaryId,items:items.map(a=>({...a,origin:{...a.origin}}))});
  }
  if(used.size!==hashes.size)return fail('unreferenced-asset');
  return {version:1,kind:'gamedraw-artwork',games,assets};
}

/** Build a detached, content-addressed in-memory bundle from explicitly provided bytes. */
export async function buildArtworkBundle(libraries:readonly ArtworkLibrary[],read:(path:string)=>Promise<Uint8Array>):Promise<ArtworkBundle>{
  const manifest:ArtworkManifest={version:1,kind:'gamedraw-artwork',games:[],assets:[]};
  const files=new Map<string,Uint8Array>(), seenLibraries=new Set<string>();let total=0,refs=0;
  for(const library of libraries){
    if(!id(library.id)||seenLibraries.has(library.id))return fail('invalid-library');seenLibraries.add(library.id);
    if(manifest.games.length+library.games.length>ARTWORK_BUNDLE_LIMITS.games)return fail('game-limit');
    for(const game of planArtworkMigration(library.games).games){
      const c=game.artworkCollection;refs+=c.items.length;if(refs>ARTWORK_BUNDLE_LIMITS.references)return fail('reference-limit');
      const items:Entry[]=[];
      for(const a of c.items){
        const source=await read(a.path);
        if(!(source instanceof Uint8Array)||!validSize(source.byteLength))return fail('asset-size-limit');
        const bytes=new Uint8Array(source),digest=await sha(bytes);
        if(a.sha256!==null&&a.sha256!==digest)return fail('source-hash-mismatch');
        const name=artworkAssetName(digest);
        if(!files.has(name)){total=addSize(total,bytes.byteLength);files.set(name,bytes);manifest.assets.push({sha256:digest,bytes:bytes.byteLength});}
        items.push({id:a.id,origin:{...a.origin},sha256:digest,width:a.width,height:a.height,format:a.format});
      }
      manifest.games.push({libraryId:library.id,gameId:game.id,primaryId:c.primaryId,items});
    }
  }
  return {manifest:readArtworkManifest(manifest),files};
}

/** Verify exactly the expected assets; return detached metadata, not permission to commit.
 * The native adapter must verify again on the staged files before atomic publication. */
export async function verifyArtworkBundle(raw:unknown,files:ReadonlyMap<string,Uint8Array>):Promise<ArtworkManifest>{
  const manifest=readArtworkManifest(raw);
  if(files.size!==manifest.assets.length)return fail('asset-set-mismatch');
  for(const a of manifest.assets){
    const bytes=files.get(artworkAssetName(a.sha256));
    if(!(bytes instanceof Uint8Array)||bytes.byteLength!==a.bytes)return fail('asset-size-mismatch');
    if(await sha(bytes)!==a.sha256)return fail('asset-hash-mismatch');
  }
  return manifest;
}

/** Report identity matches only, never overwrite a target or infer a game by title. */
export function previewArtworkRestore(manifest:unknown,targets:readonly {libraryId:string;gameId:string}[]){
  const verified=readArtworkManifest(manifest), keys=new Set<string>();
  for(const t of targets){if(!id(t.libraryId)||!id(t.gameId))return fail('invalid-target');const k=JSON.stringify([t.libraryId,t.gameId]);if(keys.has(k))return fail('duplicate-target');keys.add(k);}
  const matched:Game[]=[],unmatched:Game[]=[];
  for(const g of verified.games)(keys.has(JSON.stringify([g.libraryId,g.gameId]))?matched:unmatched).push(g);
  return {matched,unmatched,requiresExplicitCommit:true as const};
}
