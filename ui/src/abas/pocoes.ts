import { Config, NOME_RECURSO } from "../api";
import { caixa, campoNumero, campoTexto, el, rotulo, salvar, DICA_TECLAS } from "../ui";

export function pocoes(cfg: Config, redesenhar: () => void): HTMLElement {
  const p = cfg.perfis[cfg.perfil_ativo].pocoes;
  const mudar = async () => { await salvar(cfg); redesenhar(); };
  const linhas = p.regras.map((r, i) => {
    const mover = (d: number) => { const j = i + d; if (j < 0 || j >= p.regras.length) return; [p.regras[i], p.regras[j]] = [p.regras[j], p.regras[i]]; mudar(); };
    return el("tr", {},
      el("td", {}, el("strong", {}, NOME_RECURSO[r.recurso])),
      el("td", {}, caixa(r.ligado, (v) => { r.ligado = v; mudar(); })),
      el("td", {}, "abaixo de ", campoNumero(r.limite_pct, (v) => { r.limite_pct = v; mudar(); }, 1, 99), " %"),
      el("td", {}, campoTexto(r.tecla, (v) => { r.tecla = v; mudar(); }, "Q")),
      el("td", {}, campoNumero(r.espera_min_ms, (v) => { r.espera_min_ms = v; mudar(); }, 0, 60000), " ms"),
      el("td", {}, el("button", { title: "Mais prioridade", onclick: () => mover(-1) }, "↑"), el("button", { title: "Menos prioridade", onclick: () => mover(1) }, "↓")));
  });
  return el("section", {},
    el("div", { class: "cartao" },
      el("table", { class: "tabela" },
        el("thead", {}, el("tr", {}, ...["", "Ligada", "Quando", "Tecla", "Espera mínima", "Prioridade"].map((t) => el("th", {}, t)))),
        el("tbody", {}, ...linhas)),
      el("p", { class: "dica" }, "A de cima tem prioridade. Sem barra lida, nenhuma poção é tomada.")),
    el("div", { class: "cartao" },
      rotulo("Atalho para ligar e desligar", campoTexto(p.gatilho, (v) => { p.gatilho = v; mudar(); }, "X1")),
      rotulo("Queda brusca de HP (%)", campoNumero(p.queda_brusca_pct, (v) => { p.queda_brusca_pct = v; mudar(); }, 1, 99)),
      el("p", { class: "dica" }, `Se o HP cair isso de uma vez, a poção de HP vem primeiro. ${DICA_TECLAS}`)));
}
