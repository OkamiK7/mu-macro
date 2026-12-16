import { Config } from "../api";
import { campoNumero, campoTexto, el, rotulo, salvar } from "../ui";

export function configuracoes(cfg: Config, redesenhar: () => void): HTMLElement {
  const mudar = async () => { await salvar(cfg); redesenhar(); };
  const ativo = cfg.perfis[cfg.perfil_ativo];
  return el("section", {},
    el("div", { class: "cartao" },
      el("h3", {}, "Janela do MU"),
      rotulo("Nome do programa contém", campoTexto(cfg.janela.exe_contem, (v) => { cfg.janela.exe_contem = v; mudar(); }, "main.exe")),
      rotulo("Ou o título contém", campoTexto(cfg.janela.titulo_contem, (v) => { cfg.janela.titulo_contem = v; mudar(); }, "MU")),
      el("p", { class: "dica" }, "Basta um dos dois bater. Sem maiúsculas ou minúsculas.")),
    el("div", { class: "cartao" },
      el("h3", {}, "Segurança"),
      rotulo("Parada geral", campoTexto(ativo.atalhos.parar_tudo, (v) => { for (const p of cfg.perfis) p.atalhos.parar_tudo = v || "F12"; mudar(); }, "F12")),
      rotulo("Máximo de teclas por segundo", campoNumero(cfg.max_teclas_por_seg, (v) => { cfg.max_teclas_por_seg = v; mudar(); }, 1, 100)),
      rotulo("Tempo de tecla apertada (ms)", campoNumero(cfg.segurar_tecla_ms, (v) => { cfg.segurar_tecla_ms = v; mudar(); }, 10, 200))));
}
