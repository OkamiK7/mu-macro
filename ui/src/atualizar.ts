// Procura versão nova no GitHub ao abrir. Sem internet ou sem release, segue calado.
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { ask } from "@tauri-apps/plugin-dialog";

export async function procurarAtualizacao() {
  try {
    const nova = await check();
    if (!nova) return;
    const sim = await ask(`Tem versão nova (${nova.version}). Atualizar agora?`, { title: "MU Macro", kind: "info" });
    if (!sim) return;
    await nova.downloadAndInstall();
    await relaunch();
  } catch (e) {
    console.warn("atualização não verificada:", e);
  }
}
