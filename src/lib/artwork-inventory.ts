import { migrateArtwork, type LegacyArtworkGame, type Artwork } from './artwork-collections.ts';
/** Read-only metadata inventory. Paths/hashes are claims, not filesystem proofs. */
export type ArtworkRef = { gameId: string; artworkId: string };
export type ArtworkInventory = {
  games: number; inspectedGames: number; artworks: number; missing: ArtworkRef[]; unknown: ArtworkRef[];
  missingPrimary: ArtworkRef[]; invalidGames: {gameId:string; reason:'invalid-identity'|'duplicate-game'|'invalid-collection'}[];
  sharedPaths: {path:string; refs:ArtworkRef[]; conflictingHashes:boolean}[];
  duplicateContent: {sha256:string; distinctPaths:number; refs:ArtworkRef[]}[];
  unhashed: number; distinctPaths: number;
};
export function inventoryArtwork(games: readonly LegacyArtworkGame[]): ArtworkInventory {
  const out:ArtworkInventory={games:games.length,inspectedGames:0,artworks:0,missing:[],unknown:[],missingPrimary:[],invalidGames:[],sharedPaths:[],duplicateContent:[],unhashed:0,distinctPaths:0};
  const identities=new Map<string,number>();
  for(const game of games) if(typeof game?.id==='string' && game.id.trim() && !game.id.includes('\0')) identities.set(game.id,(identities.get(game.id)??0)+1);
  type Entry={ref:ArtworkRef;item:Artwork};
  const paths=new Map<string,Entry[]>(), hashes=new Map<string,Entry[]>();
  function append(map:Map<string,Entry[]>,key:string,entry:Entry){const group=map.get(key);if(group)group.push(entry);else map.set(key,[entry]);}
  for(const game of games){
    const id=typeof game?.id==='string'?game.id:'';
    if(!identities.has(id)){out.invalidGames.push({gameId:id,reason:'invalid-identity'});continue;}
    if(identities.get(id)!>1){out.invalidGames.push({gameId:id,reason:'duplicate-game'});continue;}
    let collection;
    try{collection=migrateArtwork(game);}catch{out.invalidGames.push({gameId:id,reason:'invalid-collection'});continue;}
    out.inspectedGames++;
    for(const item of collection.items){
      const ref={gameId:id,artworkId:item.id}; const entry={ref,item};
      out.artworks++;
      if(item.availability==='missing'){out.missing.push(ref);if(collection.primaryId===item.id)out.missingPrimary.push({...ref});}
      if(item.availability==='unknown')out.unknown.push(ref);
      append(paths,item.path,entry);
      if(item.sha256===null)out.unhashed++;else append(hashes,item.sha256,entry);
    }
  }
  out.distinctPaths=paths.size;
  for(const [path,entries] of paths)if(entries.length>1)out.sharedPaths.push({path,refs:entries.map(x=>({...x.ref})),conflictingHashes:new Set(entries.flatMap(x=>x.item.sha256===null?[]:[x.item.sha256])).size>1});
  for(const [sha256,entries] of hashes){const distinctPaths=new Set(entries.map(x=>x.item.path)).size;if(distinctPaths>1)out.duplicateContent.push({sha256,distinctPaths,refs:entries.map(x=>({...x.ref}))});}
  return out;
}
