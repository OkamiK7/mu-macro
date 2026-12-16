import { Barra, Config, NOME_RECURSO, PrintMu, Recurso, Regiao, aprenderNumero, printDoMu } from "../api";
import { el, mensagem, salvar } from "../ui";

const DIGITOS = "0123456789".split("");

const ORDEM: Recurso[] = ["Hp", "Sd", "Mana"];

export function calibrar(cfg: Config, redesenhar: () => void): HTMLElement {
  const raiz = el("section", {});
  let print: PrintMu | null = null;
  let barras: Barra[] = [];
  let ponto: [number, number] | null = null; // topo já marcado, esperando o fundo
  let indice = 0;
  // Marcação de número: "hp" marca onde a vigia lê o HP; "outro" só ensina dígitos.
  let modoNumero: "hp" | "outro" | null = null;
  let cantos: [number, number][] = [];

  const instrucao = el("p", { class: "dica" });
  const area = el("div", { class: "print" });
  const valor = el("input", { type: "text", inputMode: "numeric", placeholder: "ex.: 1545" });
  const linhaValor = el("div", { class: "linha" });

  const regiaoMarcada = (): Regiao => [
    Math.min(cantos[0][0], cantos[1][0]), Math.min(cantos[0][1], cantos[1][1]),
    Math.max(cantos[0][0], cantos[1][0]), Math.max(cantos[0][1], cantos[1][1]),
  ];

  const textoDigitos = () => {
    const n = cfg.numero_hp;
    const sabe = new Set((n?.digitos ?? []).map((g) => g.digito));
    const faltam = DIGITOS.filter((d) => !sabe.has(d));
    const onde = n?.regiao ? `HP marcado para ${n.largura}x${n.altura}.` : "HP ainda não marcado.";
    return `${onde} Dígitos aprendidos: ${[...sabe].sort().join(" ") || "nenhum"}.` +
      (faltam.length ? ` Faltam: ${faltam.join(" ")} (ensine com outro número que tenha esses dígitos${faltam.includes("0") ? "; o 0 é o que avisa a morte" : ""}).` : " Todos aprendidos.");
  };
  const infoDigitos = el("p", { class: "dica" }, textoDigitos());

  const aprender = async () => {
    if (!modoNumero || cantos.length < 2) return;
    try {
      const r = await aprenderNumero(regiaoMarcada(), valor.value, modoNumero === "hp");
      cfg.numero_hp = r.numero_hp; // a aba guarda a mesma config que o programa salvou
      mensagem(r.lido === null ? "Aprendido, mas ainda não consigo ler esse número." : `Aprendido. Leio ${r.lido} nesse retângulo.`, r.lido === null);
      modoNumero = null; cantos = []; valor.value = "";
      infoDigitos.textContent = textoDigitos();
      atualizar();
    } catch (e) { mensagem(String(e), true); }
  };

  const marcarNumero = (modo: "hp" | "outro") => {
    if (!print) return mensagem("Tire o print do MU primeiro.", true);
    modoNumero = modo; cantos = []; valor.value = ""; atualizar();
  };

  const atualizar = () => {
    area.replaceChildren();
    linhaValor.replaceChildren();
    if (!print) { instrucao.textContent = "Deixe o MU na frente por um instante, volte aqui e clique em Tirar print do MU."; return; }
    const img = el("img", { src: `data:image/png;base64,${print.png_base64}`, draggable: false });
    img.addEventListener("click", (ev) => clicar(ev, img));
    if (modoNumero) arrastar(img);
    area.append(img);
    for (const b of barras) for (const [x, y] of [b.topo, b.fundo]) area.append(el("div", { class: "marca", style: `left:${x * 100}%;top:${y * 100}%` }));
    if (ponto) area.append(el("div", { class: "marca", style: `left:${ponto[0] * 100}%;top:${ponto[1] * 100}%` }));
    if (cantos.length === 2) {
      const [x0, y0, x1, y1] = regiaoMarcada();
      area.append(el("div", { style: `position:absolute;left:${x0 * 100}%;top:${y0 * 100}%;width:${(x1 - x0) * 100}%;height:${(y1 - y0) * 100}%;outline:2px solid #e5484d;pointer-events:none` }));
    }
    if (modoNumero) {
      const qual = modoNumero === "hp" ? "do HP (embaixo do cristal vermelho)" : "qualquer (SD, Mana...)";
      if (cantos.length < 2) {
        instrucao.textContent = `Número ${qual}: arraste um retângulo bem justo em volta do número.`;
      } else {
        instrucao.textContent = "Confira na prévia se o número inteiro está dentro e sem sobra de fundo. Digite o valor e clique em Aprender (ou arraste de novo).";
        linhaValor.append(previa(img), valor, el("button", { class: "principal", onclick: aprender }, "Aprender"), el("button", { onclick: () => { modoNumero = null; cantos = []; atualizar(); } }, "Cancelar"));
        valor.focus();
      }
      return;
    }
    instrucao.textContent = indice < ORDEM.length
      ? `${NOME_RECURSO[ORDEM[indice]]}: clique no ${ponto ? "fundo" : "topo"} da barra (ou em Pular).`
      : `Pronto para ${print.largura}x${print.altura}. Clique em Salvar calibração.`;
  };

  const fracao = (ev: MouseEvent, img: HTMLImageElement): [number, number] => {
    const r = img.getBoundingClientRect();
    return [Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (ev.clientY - r.top) / r.height))];
  };

  // Retângulo do número: aperta, arrasta e solta sobre o print.
  const arrastar = (img: HTMLImageElement) => {
    let inicio: [number, number] | null = null;
    const caixa = el("div", { style: "position:absolute;outline:2px dashed #e5484d;pointer-events:none;display:none" });
    area.append(caixa);
    img.style.cursor = "crosshair";
    img.addEventListener("pointerdown", (ev) => { inicio = fracao(ev, img); img.setPointerCapture(ev.pointerId); ev.preventDefault(); });
    img.addEventListener("pointermove", (ev) => {
      if (!inicio) return;
      const p = fracao(ev, img);
      Object.assign(caixa.style, {
        display: "block", left: `${Math.min(inicio[0], p[0]) * 100}%`, top: `${Math.min(inicio[1], p[1]) * 100}%`,
        width: `${Math.abs(p[0] - inicio[0]) * 100}%`, height: `${Math.abs(p[1] - inicio[1]) * 100}%`,
      });
    });
    img.addEventListener("pointerup", (ev) => {
      if (!inicio) return;
      const p = fracao(ev, img);
      const [a, b] = [inicio, p];
      inicio = null;
      // Clique sem arrastar não vale como retângulo.
      if (Math.abs(a[0] - b[0]) * img.naturalWidth < 3 || Math.abs(a[1] - b[1]) * img.naturalHeight < 3) { caixa.style.display = "none"; return; }
      cantos = [a, b];
      atualizar();
    });
  };

  // O recorte marcado, ampliado 4x, para conferir se o número coube inteiro.
  const previa = (img: HTMLImageElement): HTMLCanvasElement => {
    const [x0, y0, x1, y1] = regiaoMarcada();
    const c = el("canvas", { style: "image-rendering:pixelated;border:1px solid #e5484d;max-width:100%" });
    // O tamanho real da imagem só existe depois que ela carrega.
    const desenhar = () => {
      const sx = x0 * img.naturalWidth, sy = y0 * img.naturalHeight;
      const sw = Math.max(1, (x1 - x0) * img.naturalWidth), sh = Math.max(1, (y1 - y0) * img.naturalHeight);
      c.width = Math.round(sw * 4); c.height = Math.round(sh * 4);
      const g = c.getContext("2d")!; g.imageSmoothingEnabled = false; g.drawImage(img, sx, sy, sw, sh, 0, 0, c.width, c.height);
    };
    if (img.complete && img.naturalWidth) desenhar(); else img.addEventListener("load", desenhar);
    return c;
  };

  const clicar = (ev: MouseEvent, img: HTMLImageElement) => {
    if (modoNumero) return; // número é marcado arrastando
    const p = fracao(ev, img);
    if (indice >= ORDEM.length) return;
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
      linhaValor,
      el("p", { class: "dica" }, feitas.length ? `Já calibrado: ${feitas.join("; ")}` : "Nenhuma resolução calibrada ainda.")),
    el("div", { class: "cartao" },
      el("h3", {}, "Número do HP (alerta de morte)"),
      el("div", { class: "botoes" },
        el("button", { onclick: () => marcarNumero("hp") }, "Marcar número do HP"),
        el("button", { onclick: () => marcarNumero("outro") }, "Ensinar outro número")),
      el("p", { class: "dica" }, "A vigia lê esse número em todas as contas abertas e avisa no Telegram quando ele fica em 0."),
      infoDigitos),
    area);
  atualizar();
  return raiz;
}
