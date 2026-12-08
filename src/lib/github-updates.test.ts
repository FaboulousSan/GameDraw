import { describe, it, expect } from "vitest";
import { depotGitHubValide, doitVerifierAuDemarrage, fichierWindowsPrefere, editionAsset, editionPourExe, assetPourEdition, assetsPourEdition, editionEffective, autoDownloadAutorise } from "./github-updates";
import { DEFAULT_CONFIG } from "./types";
import type { AppConfig } from "./types";
import { migrate } from "./migrations";

describe("GameDraw 1.0.6 HF3 — consentement aux mises à jour", () => {
  it("ne contacte PAS GitHub avant la réponse du premier lancement", () => {
    expect(DEFAULT_CONFIG.updatesGithubRepo).toBe("FaboulousSan/GameDraw");
    expect(DEFAULT_CONFIG.updatesConsentAnswered).toBe(false);
    expect(doitVerifierAuDemarrage(DEFAULT_CONFIG)).toBe(false);
  });
  it("permet Oui / Non, uniquement après une réponse enregistrée", () => {
    expect(doitVerifierAuDemarrage({updatesConsentAnswered:true,updatesAutoCheck:true,updatesGithubRepo:"FaboulousSan/GameDraw"})).toBe(true);
    expect(doitVerifierAuDemarrage({updatesConsentAnswered:true,updatesAutoCheck:false,updatesGithubRepo:"FaboulousSan/GameDraw"})).toBe(false);
    expect(doitVerifierAuDemarrage({updatesConsentAnswered:false,updatesAutoCheck:true,updatesGithubRepo:"FaboulousSan/GameDraw"})).toBe(false);
  });
  it("les configurations conservées lors d'une réinstallation reçoivent la question une seule fois", () => {
    const old = migrate<AppConfig>("config", {schemaVersion: DEFAULT_CONFIG.schemaVersion, updatesAutoCheck: false, updatesGithubRepo: ""});
    expect(old.updatesAutoCheck).toBe(false);
    expect(old.updatesConsentAnswered).toBe(false);
    expect(old.updatesGithubRepo).toBe("FaboulousSan/GameDraw");
    const answered = migrate<AppConfig>("config", { ...old, updatesConsentAnswered:true, updatesAutoCheck:true });
    expect(answered.updatesConsentAnswered).toBe(true);
    expect(answered.updatesAutoCheck).toBe(true);
  });
  it("refuse les dépôts mal formés et tokens malgré un accord", () => {
    for (const bad of ["https://github.com/o/r", "../r", "o/../r", "o/r?token=x", "o/r/other"])
      expect(depotGitHubValide(bad)).toBe(false);
  });
});


describe("STAB-C7 — sélection des livrables GitHub", () => {
  it("privilégie un installateur même si le portable est présent en premier", () => {
    expect(fichierWindowsPrefere([
      { name: "GameDraw-PortableV1.0.8.exe" },
      { name: "GameDraw_1.0.8_x64_en-US.msi" },
      { name: "GameDraw_1.0.8_x64-setup.exe" },
    ])).toBe("GameDraw_1.0.8_x64-setup.exe");
  });
  it("fonctionne aussi avec un nom de release/exécutable atypique", () => {
    expect(fichierWindowsPrefere([{ name: "Gamedraw Portable.exe" }, { name: "MonInstallateur.msi" }])).toBe("MonInstallateur.msi");
  });
  it("n'invente pas un téléchargeable lorsqu'il n'y en a pas", () => {
    expect(fichierWindowsPrefere([])).toBe("");
  });
});


describe("STAB-C8 — téléchargement opt-in distinct de l'installation", () => {
  it("désactive tout téléchargement auto pour les nouvelles installations et les migrations", () => {
    expect(DEFAULT_CONFIG.updatesAutoDownload).toBe(false);
    const cfg = migrate<AppConfig>("config", { schemaVersion:DEFAULT_CONFIG.schemaVersion, updatesConsentAnswered:true });
    expect(cfg.updatesAutoDownload).toBe(false);
    expect(cfg.updatesLastDownloadedTag).toBe("");
    expect(cfg.updatesLastDownloadedPath).toBe("");
  });
});


describe("1.0.8 T1 — édition et intégrité du téléchargement", () => {
  const digest = "sha256:" + "a".repeat(64);
  const assets = [{name:"GameDraw-PortableV1.0.9.exe",digest},{name:"GameDraw_1.0.9_x64-setup.exe",digest},{name:"GameDraw_1.0.9_x64_en-US.msi",digest},{name:"gamedraw.exe",digest}];
  it("sépare strictement portable, NSIS et MSI", () => {
    expect(assetPourEdition(assets,"portable")).toBe(assets[0].name);
    expect(assetPourEdition(assets,"nsis")).toBe(assets[1].name);
    expect(assetPourEdition(assets,"msi")).toBe(assets[2].name);
    expect(editionAsset(assets[3].name)).toBe("unknown");
    expect(assetsPourEdition(assets,"portable")).toEqual([assets[0]]);
  });
  it("ne télécharge rien automatiquement si édition inconnue, ambiguïté ou digest absent", () => {
    expect(assetPourEdition(assets,"unknown")).toBe("");
    expect(assetPourEdition([assets[1]],"portable")).toBe("");
    expect(assetPourEdition([assets[0],assets[0]],"portable")).toBe("");
    expect(assetPourEdition([{name:assets[0].name}],"portable")).toBe("");
  });
  it("un autre chemin ne réutilise jamais l'autorisation de l'autre édition", () => {
    const cfg = {...DEFAULT_CONFIG, updatesEdition:"portable" as const, updatesEditionExe:"portable.exe"};
    expect(editionPourExe(cfg,"portable.exe")).toBe("portable");
    expect(editionPourExe(cfg,"install.exe")).toBe("unknown");
    expect(editionPourExe(cfg,"renamed.exe")).toBe("unknown");
  });
  it("une ancienne configuration exige un choix d'édition", () => {
    const cfg=migrate<AppConfig>("config",{schemaVersion:DEFAULT_CONFIG.schemaVersion,updatesAutoDownload:true});
    expect(cfg.updatesEdition).toBe("unknown");
    expect(editionPourExe(cfg,"gamedraw.exe")).toBe("unknown");
    expect(cfg.updatesLastDownloadedAsset).toBe("");
  });
});


describe("1.0.8 T2A — détection native et consentement", () => {
  const config = {...DEFAULT_CONFIG, updatesEdition:"portable" as const, updatesEditionExe:"P", updatesAutoDownload:true};
  it("le marqueur natif MSI/NSIS prime sur une préférence portable", () => {
    expect(editionEffective(config,"P","msi")).toBe("msi");
    expect(editionEffective(config,"P","nsis")).toBe("nsis");
    expect(autoDownloadAutorise(config,"P","msi")).toBe(false);
  });
  it("pas de téléchargement automatique sans accord sur le chemin courant", () => {
    expect(autoDownloadAutorise(config,"P","portable")).toBe(true);
    expect(autoDownloadAutorise(config,"Q","portable")).toBe(false);
    expect(autoDownloadAutorise(config,"P","development")).toBe(false);
    expect(editionEffective(config,"P","unknown")).toBe("portable");
    expect(editionEffective(config,"Q","unknown")).toBe("unknown");
  });
});
