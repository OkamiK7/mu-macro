import { Config, Passo } from "../api";
import { campoNumero, campoTexto, el, rotulo, salvar, DICA_TECLAS } from "../ui";

export function combo(cfg: Config, redesenhar: () => void): HTMLElement {
  const c = cfg.perfis[cfg.perfil_ativo].combo;
  const mudar = async () => { await salvar(cfg); redesenhar(); };

  const passo = (p: Passo, i: number) => {
    const mover = (d: number) => { const j = i + d; if (j < 0 || j >= c.passos.length) return; [c.passos[i], c.passos[j]] = [c.passos[j], c.passos[i]]; mudar(); };
    let campos: HTMLElement;
    if (p.tipo === "Tecla") campos = el("span", {}, "Tecla ", campoTexto(p.tecla, (v) => { p.tecla = v; mudar(); }, "1"), " e espera ", campoNumero(p.espera_ms, (v) => { p.espera_ms = v; mudar(); }), " ms");
    else if (p.tipo === "Clique") {
      const sel = el("select", { onchange: (ev: Event) => { p.botao = (ev.target as HTMLSelectElement).value as "Esquerdo" | "Direito"; mudar(); } },
        el("option", { value: "Esquerdo", selected: p.botao === "Esquerdo" }, "esquerdo"), el("option", { value: "Direito", selected: p.botao === "Direito" }, "direito"));
      campos = el("span", {}, "Clique ", sel, " e espera ", campoNumero(p.espera_ms, (v) => { p.espera_ms = v; mudar(); }), " ms");
    } else campos = el("span", {}, "Esperar ", campoNumero(p.ms, (v) => { p.ms = v; mudar(); }), " ms");
    return el("li", {}, el("span", { class: "num" }, String(i + 1)), campos,
      el("button", { title: "Subir", onclick: () => mover(-1) }, "↑"),
      el("button", { title: "Descer", onclick: () => mover(1) }, "↓"),
      el("button", { title: "Remover", class: "perigo", onclick: () => { c.passos.splice(i, 1); mudar(); } }, "✕"));
  };

  const modo = el("select", { onchange: (ev: Event) => { c.modo = (ev.target as HTMLSelectElement).value as "Segurar" | "Alternar"; mudar(); } },
    el("option", { value: "Segurar", selected: c.modo === "Segurar" }, "Enquanto segura o botão"),
    el("option", { value: "Alternar", selected: c.modo === "Alternar" }, "Liga e desliga a cada aperto"));

  return el("section", {},
    el("div", { class: "cartao" },
      rotulo("Atalho", campoTexto(c.gatilho, (v) => { c.gatilho = v; mudar(); }, "X2")),
      rotulo("Modo", modo),
      el("p", { class: "dica" }, DICA_TECLAS)),
    el("div", { class: "cartao" },
      el("h3", {}, "Passos"),
      c.passos.length ? el("ol", { class: "passos" }, ...c.passos.map(passo)) : el("p", { class: "dica" }, "Nenhum passo ainda."),
      el("div", { class: "botoes" },
        el("button", { onclick: () => { c.passos.push({ tipo: "Tecla", tecla: "", espera_ms: 200 }); mudar(); } }, "+ Tecla"),
        el("button", { onclick: () => { c.passos.push({ tipo: "Clique", botao: "Direito", espera_ms: 200 }); mudar(); } }, "+ Clique"),
        el("button", { onclick: () => { c.passos.push({ tipo: "Esperar", ms: 200 }); mudar(); } }, "+ Espera"))));
}
