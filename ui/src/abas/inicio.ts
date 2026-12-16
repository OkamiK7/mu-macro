import { Config, EstadoUi, NOME_RECURSO, Recurso } from "../api";
import { el } from "../ui";

function barra(nome: string, v: number | null) {
  const pct = v === null ? null : Math.round(v * 100);
  return el("div", { class: "barra" },
    el("span", { class: "nome" }, nome),
    el("div", { class: "trilho" }, el("div", { class: `cheio ${nome.toLowerCase()}`, style: `width:${pct ?? 0}%` })),
    el("span", { class: "valor" }, pct === null ? "sem leitura" : `${pct}%`));
}

function linha(nome: string, ligado: boolean, sim: string, nao: string) {
  return el("div", { class: "linha-estado" }, el("span", {}, nome), el("strong", { class: ligado ? "ligado" : "desligado" }, ligado ? sim : nao));
}

export function inicio(cfg: Config, e: EstadoUi | null): HTMLElement {
  const raiz = el("section", {});
  if (!e) {
    raiz.append(el("p", {}, "Esperando o programa..."));
    return raiz;
  }
  if (e.aviso_admin) raiz.append(el("div", { class: "aviso" }, "O MU está como administrador: abra o MU Macro como administrador também"));
  const perfil = cfg.perfis[e.estado.perfil_ativo]?.nome ?? "";
  raiz.append(
    el("div", { class: "cartao" },
      linha("MU", e.mu_encontrado, "na frente", "não está na frente"),
      linha("Combo", e.estado.combo_ativo, "ligado", "desligado"),
      linha("Poções", e.estado.pocoes_ativas, "ligadas", "desligadas"),
      el("div", { class: "linha-estado" }, el("span", {}, "Perfil"), el("strong", {}, perfil))),
    el("div", { class: "cartao" },
      ...(["Hp", "Sd", "Mana"] as Recurso[]).map((r) => barra(NOME_RECURSO[r], e.niveis[r.toLowerCase() as "hp" | "sd" | "mana"]))),
    el("p", { class: "dica" }, `Parada geral: ${cfg.perfis[cfg.perfil_ativo]?.atalhos.parar_tudo || "F12"}. O macro só age com o MU na frente.`));
  return raiz;
}
