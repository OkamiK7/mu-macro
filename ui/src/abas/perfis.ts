import { Config, Perfil } from "../api";
import { campoTexto, el, mensagem, rotulo, salvar, DICA_TECLAS } from "../ui";

export function perfis(cfg: Config, redesenhar: () => void): HTMLElement {
  const mudar = async () => { await salvar(cfg); redesenhar(); };
  const copia = (p: Perfil): Perfil => JSON.parse(JSON.stringify(p));
  const linhas = cfg.perfis.map((p, i) =>
    el("li", { class: i === cfg.perfil_ativo ? "ativo" : "" },
      el("input", { type: "radio", name: "ativo", checked: i === cfg.perfil_ativo, onchange: () => { cfg.perfil_ativo = i; mudar(); } }),
      campoTexto(p.nome, (v) => { p.nome = v || `Perfil ${i + 1}`; mudar(); }),
      el("button", { onclick: () => { const n = copia(p); n.nome = `${p.nome} (cópia)`; cfg.perfis.push(n); mudar(); } }, "Duplicar"),
      el("button", { class: "perigo", onclick: () => {
        if (cfg.perfis.length === 1) return mensagem("Tem que sobrar pelo menos um perfil.", true);
        if (!confirm(`Apagar o perfil ${p.nome}?`)) return;
        cfg.perfis.splice(i, 1);
        if (cfg.perfil_ativo >= cfg.perfis.length) cfg.perfil_ativo = cfg.perfis.length - 1;
        else if (cfg.perfil_ativo > i) cfg.perfil_ativo--;
        mudar();
      } }, "Apagar")));
  const ativo = cfg.perfis[cfg.perfil_ativo];
  return el("section", {},
    el("div", { class: "cartao" },
      el("ul", { class: "perfis" }, ...linhas),
      el("button", { onclick: () => { const n = copia(cfg.perfis[0]); n.nome = `Perfil ${cfg.perfis.length + 1}`; n.combo.passos = []; cfg.perfis.push(n); mudar(); } }, "+ Novo perfil")),
    el("div", { class: "cartao" },
      rotulo("Atalho para o próximo perfil", campoTexto(ativo.atalhos.proximo_perfil, (v) => { for (const p of cfg.perfis) p.atalhos.proximo_perfil = v; mudar(); }, "Ctrl+F7")),
      el("p", { class: "dica" }, `Vale para todos os perfis. Vazio desliga. ${DICA_TECLAS}`)));
}
