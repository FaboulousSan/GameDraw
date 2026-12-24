import { verifyArtworkBundle, type ArtworkBundle, type ArtworkManifest } from './artwork-bundle.ts';

type Game = ArtworkManifest['games'][number];
type Item = Game['items'][number];
export type ArtworkRestoreItemStatus = 'identical' | 'metadata-differs' | 'same-content-other-id' | 'id-conflict' | 'new';
export type ArtworkRestoreItem = { artworkId: string; sha256: string; status: ArtworkRestoreItemStatus };
export type ArtworkRestoreGame = {
  libraryId: string; gameId: string; status: 'matched' | 'backup-only' | 'current-only';
  primary: 'same' | 'different' | 'not-comparable';
  orderDiffers: boolean; items: ArtworkRestoreItem[]; currentOnly: number;
};
export type ArtworkRestorePlan = {
  version: 1; games: ArtworkRestoreGame[];
  counts: Record<ArtworkRestoreItemStatus, number> & { matchedGames: number; backupOnlyGames: number; currentOnlyGames: number; currentOnlyItems: number; primaryDifferences: number; orderDifferences: number };
  additionalAssets: { sha256: string; bytes: number }[]; additionalBytes: number;
  requiresExplicitCommit: true; readOnly: true;
};
const key = (g: Game) => JSON.stringify([g.libraryId, g.gameId]);
const primaryHash = (g: Game) => g.items.find(a => a.id === g.primaryId)?.sha256 ?? null;
function sameMetadata(a: Item,b: Item): boolean {
  return a.origin.provider === b.origin.provider && a.origin.reference === b.origin.reference && a.width === b.width && a.height === b.height && a.format === b.format;
}

/** Preflight only. Both in-memory bundles are checked against their bytes before comparing.
 * No destination paths, writes, inferred matches, automatic primary change or game creation.
 * A future native transaction must revalidate its own staged bytes and live target under the lease.
 */
export async function planVerifiedArtworkRestore(backup: ArtworkBundle, current: ArtworkBundle): Promise<ArtworkRestorePlan> {
  const source = await verifyArtworkBundle(backup.manifest, backup.files);
  const target = await verifyArtworkBundle(current.manifest, current.files);
  const byGame = new Map(target.games.map(g => [key(g),g]));
  const targetHashes = new Set(target.assets.map(a => a.sha256));
  const sourceAssets = new Map(source.assets.map(a => [a.sha256,a]));
  const additional = new Map<string,{sha256:string;bytes:number}>();
  const plan: ArtworkRestorePlan = {version:1, games:[], counts:{identical:0,'metadata-differs':0,'same-content-other-id':0,'id-conflict':0,new:0,matchedGames:0,backupOnlyGames:0,currentOnlyGames:0,currentOnlyItems:0,primaryDifferences:0,orderDifferences:0}, additionalAssets:[], additionalBytes:0,requiresExplicitCommit:true,readOnly:true};
  for(const g of source.games){
    const existing = byGame.get(key(g));
    if(!existing){
      plan.counts.backupOnlyGames++;
      plan.games.push({libraryId:g.libraryId,gameId:g.gameId,status:'backup-only',primary:'not-comparable',orderDiffers:false,items:[],currentOnly:0});
      continue;
    }
    byGame.delete(key(g));
    plan.counts.matchedGames++;
    const ids = new Map(existing.items.map(a=>[a.id,a]));
    const hashes = new Set(existing.items.map(a=>a.sha256));
    const sourceHashes = new Set(g.items.map(a=>a.sha256));
    const currentOnly = existing.items.filter(a=>!sourceHashes.has(a.sha256)).length;
    const primary = primaryHash(g)===primaryHash(existing)?'same':'different';
    // Compare relative order of shared content only. Additions/removals are counted separately.
    const sourceOrder = g.items.filter(a=>hashes.has(a.sha256)).map(a=>a.sha256);
    const targetOrder = existing.items.filter(a=>sourceHashes.has(a.sha256)).map(a=>a.sha256);
    const orderDiffers = sourceOrder.some((h,i)=>h!==targetOrder[i]);
    const items: ArtworkRestoreItem[] = [];
    for(const a of g.items){
      const sameId = ids.get(a.id);
      let status: ArtworkRestoreItemStatus;
      if(sameId) status = sameId.sha256!==a.sha256?'id-conflict':sameMetadata(a,sameId)?'identical':'metadata-differs';
      else status = hashes.has(a.sha256)?'same-content-other-id':'new';
      plan.counts[status]++;
      items.push({artworkId:a.id,sha256:a.sha256,status});
      // Only non-conflicting additions to existing games enter this storage estimate.
      if(status==='new'&&!targetHashes.has(a.sha256)){
        const asset = sourceAssets.get(a.sha256)!;
        additional.set(a.sha256,{...asset});
      }
    }
    plan.counts.currentOnlyItems+=currentOnly;
    if(primary==='different')plan.counts.primaryDifferences++;
    if(orderDiffers)plan.counts.orderDifferences++;
    plan.games.push({libraryId:g.libraryId,gameId:g.gameId,status:'matched',primary,orderDiffers,items,currentOnly});
  }
  for(const g of byGame.values()){
    plan.counts.currentOnlyGames++;
    plan.counts.currentOnlyItems+=g.items.length;
    plan.games.push({libraryId:g.libraryId,gameId:g.gameId,status:'current-only',primary:'not-comparable',orderDiffers:false,items:[],currentOnly:g.items.length});
  }
  plan.additionalAssets=[...additional.values()].sort((a,b)=>a.sha256.localeCompare(b.sha256));
  plan.additionalBytes=plan.additionalAssets.reduce((sum,a)=>sum+a.bytes,0);
  return plan;
}

/** Share only numeric counters; never expose identities or hashes. Not a commit token. */
export function summarizeArtworkRestore(plan: ArtworkRestorePlan) {
  return {version:1, ...plan.counts, additionalAssets:plan.additionalAssets.length, additionalBytes:plan.additionalBytes, readOnly:true};
}
