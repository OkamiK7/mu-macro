import "./estilo.css";
import { Config, EstadoUi, aoMudarEstado, lerConfig, lerEstado } from "./api";
import { el, mensagem } from "./ui";
import { procurarAtualizacao } from "./atualizar";
import { inicio } from "./abas/inicio";
import { combo } from "./abas/combo";
import { pocoes } from "./abas/pocoes";
import { calibrar } from "./abas/calibrar";
import { perfis } from "./abas/perfis";
import { configuracoes } from "./abas/config";

type Aba = "Início" | "Combo" | "Poções" | "Calibrar" | "Perfis" | "Configurações";
const ABAS: Aba[] = ["Início", "Combo", "Poções", "Calibrar", "Perfis", "Configurações"];

let cfg: Config;
let estado: EstadoUi | null = null;
let aba: Aba = "Início";

function desenharAbas() {
  document.getElementById("abas")!.replaceChildren(
    el("strong", { class: "marca-app" }, "MU Macro"),
    ...ABAS.map((a) => el("button", { class: a === aba ? "aba ativa" : "aba", onclick: () => { aba = a; desenhar(); } }, a)));
}

function desenhar() {
  desenharAbas();
  const redesenhar = () => desenhar();
  const conteudo = document.getElementById("conteudo")!;
  const telas: Record<Aba, () => HTMLElement> = {
    "Início": () => inicio(cfg, estado),
    "Combo": () => combo(cfg, redesenhar),
    "Poções": () => pocoes(cfg, redesenhar),
    "Calibrar": () => calibrar(cfg, redesenhar),
    "Perfis": () => perfis(cfg, redesenhar),
    "Configurações": () => configuracoes(cfg, redesenhar),
  };
  conteudo.replaceChildren(telas[aba]());
}

async function iniciar() {
  try {
    cfg = await lerConfig();
    estado = await lerEstado();
  } catch (e) {
    mensagem(String(e), true);
    return;
  }
  desenhar();
  await aoMudarEstado((e) => {
    const perfilMudou = estado?.estado.perfil_ativo !== e.estado.perfil_ativo;
    estado = e;
    if (perfilMudou) { cfg.perfil_ativo = e.estado.perfil_ativo; if (aba !== "Calibrar") desenhar(); }
    else if (aba === "Início") desenhar();
  });
}

iniciar();
procurarAtualizacao();
