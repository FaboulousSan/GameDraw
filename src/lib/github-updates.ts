import type { AppConfig } from "./types";
import type { GithubRelease } from "./api";

/** La recherche auto n'a lieu qu'au démarrage, jamais en boucle ni à chaque onglet. */
export function doitVerifierAuDemarrage(config: Pick<AppConfig, "updatesAutoCheck" | "updatesConsentAnswered" | "updatesGithubRepo">): boolean {
  return config.updatesConsentAnswered && config.updatesAutoCheck && depotGitHubValide(config.updatesGithubRepo);
}

/** Only update-related preferences invalidate an in-flight startup lookup.
 * Separate transfer consent from detection, so disabling downloads does not hide a valid notification. */
export function startupConsentKeys(config: Pick<AppConfig, "updatesAutoCheck" | "updatesConsentAnswered" | "updatesGithubRepo" | "updatesChannel" | "updatesAutoDownload" | "updatesEdition" | "updatesEditionExe">) {
  const check = JSON.stringify([config.updatesAutoCheck, config.updatesConsentAnswered, config.updatesGithubRepo, config.updatesChannel]);
  return { check, download: JSON.stringify([check, config.updatesAutoDownload, config.updatesEdition, config.updatesEditionExe]) };
}
/** Permission is asynchronous: consent must still hold immediately before dispatch. */
export async function notifyUpdateIfCurrent(current: () => boolean, permission: () => Promise<boolean>, notify: () => void | Promise<void>): Promise<void> {
  if (!current() || !await permission() || !current()) return;
  await notify();
}

/** Ne pas envoyer de chemins, d'URLs et de tokens dans le nom de dépôt. */
export function depotGitHubValide(repository: string): boolean {
  return /^[a-zA-Z0-9][a-zA-Z0-9_.-]{0,99}\/[a-zA-Z0-9][a-zA-Z0-9_.-]{0,99}$/.test(repository.trim());
}

/**
 * Ancienne préférence conservée pour les tests C7 ; T1 utilise assetPourEdition ; le nom du fichier
 * n'a jamais d'incidence sur la détection de la nouvelle version.
 * Un portable peut être proposé, mais n'est pas le choix par défaut si un
 * installateur NSIS ou MSI est disponible.
 */
export function fichierWindowsPrefere(assets: readonly { name: string }[]): string {
  const nsis = assets.find((a) => /(?:^|[-_ ])setup\.exe$/i.test(a.name));
  const msi = assets.find((a) => /\.msi$/i.test(a.name));
  const exe = assets.find((a) => /\.exe$/i.test(a.name));
  return (nsis ?? msi ?? exe)?.name ?? "";
}

export type UpdateEdition = AppConfig["updatesEdition"];
export type RuntimeEdition = UpdateEdition | "development";
/** Native MSI/NSIS marker (or official portable filename) wins over old preferences. */
export function editionEffective(config: Pick<AppConfig, "updatesEdition" | "updatesEditionExe">, exe: string, detected: RuntimeEdition): UpdateEdition {
  if (detected === "development") return "unknown";
  if (["portable", "nsis", "msi"].includes(detected)) return detected as UpdateEdition;
  return editionPourExe(config, exe);
}
/** An opt-in is tied to both executable path and edition, even with native detection. */
export function autoDownloadAutorise(config: Pick<AppConfig, "updatesEdition" | "updatesEditionExe" | "updatesAutoDownload">, exe: string, detected: RuntimeEdition): boolean {
  const edition = editionEffective(config, exe, detected);
  return config.updatesAutoDownload === true && edition !== "unknown" && editionPourExe(config, exe) === edition;
}
/** Classify explicit names only. A generic EXE is never silently treated as a portable. */
export function editionAsset(name: string): UpdateEdition {
  if (/\.msi$/i.test(name)) return "msi";
  if (/(?:^|[-_ ])setup\.exe$/i.test(name)) return "nsis";
  if (/(?:^|[-_ ])portable(?:v?\d[^/\\]*)?\.exe$/i.test(name)) return "portable";
  return "unknown";
}
export function editionPourExe(config: Pick<AppConfig, "updatesEdition" | "updatesEditionExe">, exe: string): UpdateEdition {
  return exe && config.updatesEditionExe === exe && ["portable", "nsis", "msi"].includes(config.updatesEdition) ? config.updatesEdition : "unknown";
}
export function assetPourEdition(assets: readonly { name: string; digest?: string | null }[], edition: UpdateEdition): string {
  if (edition === "unknown") return "";
  const matching = assets.filter(a => editionAsset(a.name) === edition);
  return matching.length === 1 && /^sha256:[a-f0-9]{64}$/i.test(matching[0].digest ?? "") ? matching[0].name : "";
}
export function assetsPourEdition<T extends { name: string }>(assets: readonly T[], edition: UpdateEdition): T[] {
  return assets.filter(a => edition === "unknown" || editionAsset(a.name) === edition);
}


/** A manual download must reference one bounded asset, not the first matching name. */
export function selectedDownloadAsset(release: GithubRelease | null, name: string, edition: UpdateEdition) {
  if (!release || !name || (edition !== "unknown" && editionAsset(name) !== edition)) return null;
  const matching = release.assets.filter(a => a.name === name);
  if (matching.length !== 1) return null;
  const asset = matching[0];
  if (!asset.digest || !/^sha256:[a-f0-9]{64}$/i.test(asset.digest) || !Number.isSafeInteger(asset.size) || asset.size <= 0 || asset.size > 600 * 1024 * 1024) return null;
  return Object.freeze({name: asset.name, digest: asset.digest.toLowerCase(), size: asset.size});
}

export type CachedUpdate = Readonly<{path:string; tag:string; assetName:string; digest:string; size:number; exe:string; channel:'stable'|'beta'; edition:UpdateEdition}>;
type Receipt = Pick<AppConfig,'updatesLastDownloadedPath'|'updatesLastDownloadedTag'|'updatesLastDownloadedAsset'|'updatesLastDownloadedExe'|'updatesChannel'>;
/** Never guess an edition, or reuse a receipt for another release or executable. */
export function selectedCachedUpdate(config:Receipt, release:GithubRelease|null, selectedAsset:string, exe:string, edition:UpdateEdition):CachedUpdate|null {
  if(!release || !exe || edition==='unknown' || !config.updatesLastDownloadedPath || config.updatesLastDownloadedExe!==exe || config.updatesLastDownloadedTag!==release.tag || config.updatesLastDownloadedAsset!==selectedAsset || editionAsset(selectedAsset)!==edition) return null;
  const matching=release.assets.filter(a=>a.name===selectedAsset);
  if(matching.length!==1) return null;
  const asset=matching[0];
  if(!asset.digest || !/^sha256:[A-Fa-f0-9]{64}$/.test(asset.digest) || !Number.isSafeInteger(asset.size) || asset.size<=0 || asset.size>600*1024*1024) return null;
  return Object.freeze({path:config.updatesLastDownloadedPath,tag:release.tag,assetName:selectedAsset,digest:asset.digest.toLowerCase(),size:asset.size,exe,channel:config.updatesChannel,edition});
}
export function cacheIdentity(value:CachedUpdate|null):string {return value ? JSON.stringify(value) : '';}
/** Check every time before revealing the file. A late response cannot act on a different selection. */
export async function inspectCachedUpdate(request:CachedUpdate, current:()=>CachedUpdate|null, matches:(path:string,digest:string,size:number)=>Promise<boolean>, reveal:(path:string)=>Promise<void>):Promise<'shown'|'invalid'|'stale'> {
  const key=cacheIdentity(request);
  if(cacheIdentity(current())!==key) return 'stale';
  const valid=await matches(request.path,request.digest,request.size);
  if(cacheIdentity(current())!==key) return 'stale';
  if(!valid) return 'invalid';
  await reveal(request.path);
  return cacheIdentity(current())===key?'shown':'stale';
}

/** Match the name produced by the native no-clobber downloader (0..49).
 * This is only a UI filter; the native signature and byte checks are authoritative. */
function cachedNameMatches(path: string, assetName: string): boolean {
  const name = path.split(/[\\/]/).at(-1);
  if (name === assetName) return true;
  const dot = assetName.lastIndexOf(".");
  if (dot < 0) return false;
  const stem = assetName.slice(0, dot), ext = assetName.slice(dot);
  for (let index = 1; index < 50; index++) {
    if (name === `${stem} (${index})${ext}`) return true;
  }
  return false;
}
/** Signed qualification only: a selected, exact stable release for a natively installed edition. */
export function signedCachedUpdate(value: CachedUpdate | null, detected: RuntimeEdition): CachedUpdate | null {
  if (!value || (detected !== "msi" && detected !== "nsis") || value.edition !== detected || !/^v(?:0|[1-9]\d{0,8})\.(?:0|[1-9]\d{0,8})\.(?:0|[1-9]\d{0,8})$/.test(value.tag) || value.size > 128*1024*1024) return null;
  const version = value.tag.slice(1);
  const prefix = `GameDraw_${version}_x64_`;
  const validName = detected === "nsis"
    ? value.assetName === `GameDraw_${version}_x64-setup.exe`
    : value.assetName.startsWith(prefix) && /^[A-Za-z]{2}(?:-[A-Za-z]{2})?\.msi$/.test(value.assetName.slice(prefix.length));
  if (!validName || !cachedNameMatches(value.path, value.assetName) || !Number.isSafeInteger(value.size) || value.size <= 0 || !/^sha256:[a-f0-9]{64}$/i.test(value.digest)) return null;
  return value;
}
export function signedRequest(value: CachedUpdate) {
  return {path:value.path, tag:value.tag, assetName:value.assetName, expectedDigest:value.digest, expectedSize:value.size};
}

/** Only a recognized Windows portable, exact stable release and official portable asset. */
export function portableSignedCachedUpdate(value: CachedUpdate | null, detected: RuntimeEdition): CachedUpdate | null {
  if (!value || detected !== "portable" || value.edition !== "portable" || !/^v(?:0|[1-9]\d{0,8})\.(?:0|[1-9]\d{0,8})\.(?:0|[1-9]\d{0,8})$/.test(value.tag)) return null;
  if (value.assetName !== `GameDraw-PortableV${value.tag.slice(1)}.exe` || !cachedNameMatches(value.path, value.assetName) || !Number.isSafeInteger(value.size) || value.size <= 0 || value.size > 600*1024*1024 || !/^sha256:[a-f0-9]{64}$/i.test(value.digest)) return null;
  return value;
}
