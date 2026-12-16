import { Barra, Config, NOME_RECURSO, PrintMu, Recurso, printDoMu } from "../api";
import { el, mensagem, salvar } from "../ui";

const ORDEM: Recurso[] = ["Hp", "Sd", "Mana"];

export function calibrar(cfg: Config, redesenhar: () => void): HTMLElement {
  const raiz = el("section", {});
  let print: PrintMu | null = null;
  let barras: Barra[] = [];
  let ponto: [number, number] | null = null; // topo já marcado, esperando o fundo
  let indice = 0;

  const instrucao = el("p", { class: "dica" });
  const area = el("div", { class: "print" });

  const atualizar = () => {
    area.replaceChildren();
    if (!print) { instrucao.textContent = "Deixe o MU na frente por um instante, volte aqui e clique em Tirar print do MU."; return; }
    const img = el("img", { src: `data:image/png;base64,${print.png_base64}`, draggable: false });
    img.addEventListener("click", (ev) => clicar(ev, img));
    area.append(img);
    for (const b of barras) for (const [x, y] of [b.topo, b.fundo]) area.append(el("div", { class: "marca", style: `left:${x * 100}%;top:${y * 100}%` }));
    if (ponto) area.append(el("div", { class: "marca", style: `left:${ponto[0] * 100}%;top:${ponto[1] * 100}%` }));
    instrucao.textContent = indice < ORDEM.length
      ? `${NOME_RECURSO[ORDEM[indice]]}: clique no ${ponto ? "fundo" : "topo"} da barra (ou em Pular).`
      : `Pronto para ${print.largura}x${print.altura}. Clique em Salvar calibração.`;
  };

  const clicar = (ev: MouseEvent, img: HTMLImageElement) => {
    if (indice >= ORDEM.length) return;
    const r = img.getBoundingClientRect();
    const p: [number, number] = [Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (ev.clientY - r.top) / r.height))];
    if (!ponto) ponto = p;
    else { barras.push({ recurso: ORDEM[indice], topo: ponto, fundo: p }); ponto = null; indice++; }
    atualizar();
  };

  const tirar = async () => {
    try { print = await printDoMu(); barras = []; ponto = null; indice = 0; atualizar(); }
    catch (e) { mensagem(String(e), true); }
  };

  const gravar = async () => {
    if (!print || !barras.length) return mensagem("Marque pelo menos uma barra.", true);
    cfg.calibracoes = cfg.calibracoes.filter((c) => c.largura !== print!.largura || c.altura !== print!.altura);
    cfg.calibracoes.push({ largura: print.largura, altura: print.altura, barras });
    if (await salvar(cfg)) redesenhar();
  };

  const feitas = cfg.calibracoes.map((c) => `${c.largura}x${c.altura} (${c.barras.map((b) => NOME_RECURSO[b.recurso]).join(", ")})`);
  raiz.append(
    el("div", { class: "cartao" },
      el("div", { class: "botoes" },
        el("button", { onclick: tirar }, "Tirar print do MU"),
        el("button", { onclick: () => { if (print && indice < ORDEM.length) { ponto = null; indice++; atualizar(); } } }, "Pular barra"),
        el("button", { onclick: () => { barras = []; ponto = null; indice = 0; atualizar(); } }, "Recomeçar"),
        el("button", { class: "principal", onclick: gravar }, "Salvar calibração")),
      instrucao,
      el("p", { class: "dica" }, feitas.length ? `Já calibrado: ${feitas.join("; ")}` : "Nenhuma resolução calibrada ainda.")),
    area);
  atualizar();
  return raiz;
}
