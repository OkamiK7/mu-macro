// Regras do servidor de alertas, sem nada da Cloudflare: o banco e o Telegram chegam por `Deps`.
import type { Deps, Pc } from "./tipos";

export const LIMITE_POR_HORA = 300;
export const HORA_MS = 3_600_000;
export const CODIGO_MS = 10 * 60_000;
export const SEM_SINAL_MS = 6 * 60_000;

const json = (corpo: unknown, status = 200) =>
  new Response(JSON.stringify(corpo), { status, headers: { "content-type": "application/json; charset=utf-8" } });
const vazio = (status: number) => new Response(null, { status });
const naoAutorizado = () => json({ erro: "nao_autorizado" }, 401);

export async function sha256(texto: string): Promise<string> {
  const bytes = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(texto));
  return [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

async function lerJson(req: Request): Promise<Record<string, unknown>> {
  try {
    const v = await req.json();
    return v && typeof v === "object" ? (v as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

async function autenticar(req: Request, d: Deps): Promise<Pc | null> {
  const m = /^Bearer ([0-9a-f]+)\.([0-9a-f]+)$/.exec(req.headers.get("authorization") ?? "");
  if (!m) return null;
  const pc = await d.banco.pcPorId(m[1]);
  if (!pc) return null;
  return pc.chave_hash === (await sha256(m[2])) ? pc : null;
}

/** Manda uma mensagem ao chat do PC respeitando o limite por hora. Devolve se mandou. */
/** `contar = false`: resposta a um pedido do próprio usuário (/print), fora do limite por hora. */
export async function mandarAviso(d: Deps, pc: Pc, texto: string, foto?: Uint8Array, contar = true): Promise<boolean> {
  if (pc.chat_id === null) return false;
  if (!contar) {
    if (foto) await d.tg.enviarFoto(pc.chat_id, foto, texto);
    else await d.tg.enviar(pc.chat_id, texto);
    return true;
  }
  const agora = d.agora();
  let { hora_inicio, hora_contagem } = pc;
  if (agora - hora_inicio >= HORA_MS) {
    hora_inicio = agora;
    hora_contagem = 0;
  }
  if (hora_contagem >= LIMITE_POR_HORA) {
    pc.descartados += 1;
    await d.banco.atualizarPc(pc.id, { hora_inicio, hora_contagem, descartados: pc.descartados });
    return false;
  }
  hora_contagem += 1;
  Object.assign(pc, { hora_inicio, hora_contagem });
  await d.banco.atualizarPc(pc.id, { hora_inicio, hora_contagem });
  if (foto) await d.tg.enviarFoto(pc.chat_id, foto, texto);
  else await d.tg.enviar(pc.chat_id, texto);
  return true;
}

/** Limite do sendPhoto do Telegram. */
const FOTO_MAX = 10 * 1024 * 1024;

/** A foto do evento (JPEG em base64); inválida ou grande demais vira só texto. */
function lerFoto(v: unknown): Uint8Array | undefined {
  if (typeof v !== "string" || v.length === 0 || v.length > Math.ceil(FOTO_MAX / 3) * 4) return undefined;
  try {
    return Uint8Array.from(atob(v), (c) => c.charCodeAt(0));
  } catch {
    return undefined;
  }
}

function textoDoEvento(pc: Pc, corpo: Record<string, unknown>): string | null {
  const janela = typeof corpo.janela === "string" ? corpo.janela.slice(0, 40) : "MU";
  switch (corpo.tipo) {
    case "janela_fechada":
      return `🔴 ${pc.nome}: a janela ${janela} do MU fechou.`;
    case "tela_parada": {
      const min = Number.isInteger(corpo.minutos) ? (corpo.minutos as number) : 0;
      return `🟠 ${pc.nome}: a tela do ${janela} está parada há ${min} min.`;
    }
    case "morreu": {
      // Versões até a 0.1.2 mandam só a janela; as novas mandam também quem matou.
      const texto = (v: unknown) => (typeof v === "string" && v.trim() ? v.trim().slice(0, 40) : null);
      const [quem, matador, mapa] = [texto(corpo.personagem), texto(corpo.matador), texto(corpo.mapa)];
      if (!quem) return `💀 ${pc.nome}: o personagem do ${janela} morreu.`;
      const onde = mapa ? ` em ${mapa}` : "";
      if (corpo.causa === "player" && matador) return `💀 ${pc.nome}: ${quem} foi morto pelo player ${matador}${onde}.`;
      if (corpo.causa === "mob" && matador) return `💀 ${pc.nome}: ${quem} foi morto pelo boss/mob de evento ${matador}${onde}.`;
      return `💀 ${pc.nome}: ${quem} morreu para os mobs do spot${onde}.`;
    }
    case "print": {
      if (typeof corpo.janela !== "string") return `📸 ${pc.nome}: nenhuma janela do MU aberta.`;
      // Versões até a 0.1.4 não mandam o motivo; as novas dizem por que não há imagem atual.
      const motivo = typeof corpo.motivo === "string" && corpo.motivo.trim() ? corpo.motivo.trim().slice(0, 80) : null;
      const antiga = typeof corpo.antiga === "string" && /^\d\d:\d\d$/.test(corpo.antiga) ? corpo.antiga : null;
      if (typeof corpo.foto === "string") {
        return antiga && motivo ? `📸 ${pc.nome}: ${janela} (imagem das ${antiga}; agora: ${motivo}).` : `📸 ${pc.nome}: ${janela}`;
      }
      return `📸 ${pc.nome}: ${janela} sem imagem (${motivo ?? "minimizada?"}).`;
    }
    case "teste":
      return `🔔 ${pc.nome}: teste do MU Macro. Os alertas estão chegando.`;
    default:
      return null;
  }
}

async function rotasDoPc(req: Request, d: Deps, rota: string): Promise<Response> {
  const pc = await autenticar(req, d);
  if (!pc) return naoAutorizado();

  if (req.method === "GET" && rota === "/mobs-evento") {
    return json({ nomes: await d.banco.mobsEvento() });
  }
  if (req.method === "GET" && rota === "/pcs/eu") {
    return json({ nome: pc.nome, telegram_ligado: pc.chat_id !== null, print_pedido: await d.banco.usarPedidoPrint(pc.id) });
  }
  if (req.method === "POST" && rota === "/pcs/codigo") {
    const codigo = d.aleatorio(4).toUpperCase();
    await d.banco.salvarCodigo(codigo, pc.id, d.agora() + CODIGO_MS);
    return json({ codigo, link: `https://t.me/${d.botNome}?start=${codigo}` });
  }
  if (req.method === "POST" && rota === "/sinal") {
    const corpo = await lerJson(req);
    const janelas = Number.isInteger(corpo.janelas) ? Math.max(0, Math.min(1000, corpo.janelas as number)) : 0;
    const vigia_ligada = corpo.vigia_ligada === true;
    const voltou = pc.avisado_offline;
    const campos: Partial<Pc> = { ultimo_sinal: d.agora(), janelas, vigia_ligada, avisado_offline: false };
    const nome = typeof corpo.nome === "string" ? corpo.nome.trim() : "";
    if (nome.length >= 1 && nome.length <= 40 && nome !== pc.nome) {
      campos.nome = nome;
      pc.nome = nome;
    }
    await d.banco.atualizarPc(pc.id, campos);
    if (voltou) await mandarAviso(d, pc, `✅ ${pc.nome} voltou a dar sinal.`);
    return vazio(204);
  }
  if (req.method === "POST" && rota === "/eventos") {
    const corpo = await lerJson(req);
    const texto = textoDoEvento(pc, corpo);
    if (!texto) return json({ erro: "evento_invalido" }, 400);
    if (pc.chat_id === null) return json({ erro: "telegram_nao_ligado" }, 409);
    await mandarAviso(d, pc, texto, lerFoto(corpo.foto), corpo.tipo !== "print");
    return vazio(202);
  }
  return json({ erro: "nao_encontrado" }, 404);
}

export async function tratar(req: Request, d: Deps): Promise<Response> {
  const rota = new URL(req.url).pathname.replace(/\/+$/, "") || "/";
  if (req.method === "POST" && rota === "/pcs") {
    const corpo = await lerJson(req);
    const nome = typeof corpo.nome === "string" ? corpo.nome.trim() : "";
    if (nome.length < 1 || nome.length > 40) return json({ erro: "nome_invalido" }, 400);
    if (!(await d.podeCadastrar(req.headers.get("cf-connecting-ip") ?? "sem-ip"))) {
      return json({ erro: "muitos_cadastros" }, 429);
    }
    const id = d.aleatorio(9);
    const chave = d.aleatorio(24);
    await d.banco.criarPc({
      id, chave_hash: await sha256(chave), nome, chat_id: null, criado: d.agora(), ultimo_sinal: null,
      vigia_ligada: false, janelas: 0, avisado_offline: false, hora_inicio: 0, hora_contagem: 0, descartados: 0,
    });
    return json({ id, chave }, 201);
  }
  if (req.method === "POST" && rota === "/telegram") return webhookTelegram(req, d);
  if (rota === "/pcs/eu" || rota === "/pcs/codigo" || rota === "/sinal" || rota === "/eventos" || rota === "/mobs-evento") {
    return rotasDoPc(req, d, rota);
  }
  return json({ erro: "nao_encontrado" }, 404);
}

const AJUDA = "Este é o bot de alertas do MU Macro.\n" +
  "Para ligar um PC, abra o MU Macro, vá na aba Alertas e aperte \"Ligar meu Telegram\".\n" +
  "/ligar CÓDIGO liga o PC pelo código que aparece no MU Macro (dá para mandar do celular)\n" +
  "/print manda o print das janelas do MU\n/status mostra seus PCs\n/desligar para de mandar alertas aqui\n/apagar apaga tudo o que está guardado sobre você";

const pcs = (n: number) => (n === 1 ? "1 PC" : `${n} PCs`);

async function comandoDoBot(d: Deps, chat: number, texto: string): Promise<string> {
  const [comando, arg] = texto.trim().split(/\s+/, 2);
  switch (comando.split("@")[0].toLowerCase()) {
    case "/start":
    case "/ligar": {
      if (!arg) return comando.toLowerCase().startsWith("/ligar") ? "Mande /ligar seguido do código que aparece no MU Macro, na aba Alertas." : AJUDA;
      const pcId = await d.banco.usarCodigo(arg.toUpperCase(), d.agora());
      const pc = pcId ? await d.banco.pcPorId(pcId) : null;
      if (!pc) return "Esse código não vale mais. Gere outro no MU Macro, na aba Alertas.";
      await d.banco.atualizarPc(pc.id, { chat_id: chat, avisado_offline: false });
      return `Pronto! "${pc.nome}" vai te avisar aqui.`;
    }
    case "/status": {
      const lista = await d.banco.pcsDoChat(chat);
      if (lista.length === 0) return "Nenhum PC está ligado a este chat.";
      const linhas = lista.map((pc) => {
        const sinal = pc.ultimo_sinal === null
          ? "ainda sem sinal"
          : `último sinal há ${Math.floor((d.agora() - pc.ultimo_sinal) / 60_000)} min`;
        const janelas = pc.janelas === 1 ? "1 janela" : `${pc.janelas} janelas`;
        return `• ${pc.nome}: ${sinal}, ${janelas}, vigia ${pc.vigia_ligada ? "ligada" : "desligada"}`;
      });
      return `Seus PCs:\n${linhas.join("\n")}`;
    }
    case "/print": {
      const lista = await d.banco.pcsDoChat(chat);
      if (lista.length === 0) return "Nenhum PC está ligado a este chat.";
      await d.banco.pedirPrint(lista.map((pc) => pc.id), d.agora());
      return `Pedi o print das janelas do MU a ${pcs(lista.length)}. Chega em até 2 minutos, se o MU Macro estiver aberto com a vigia ligada.`;
    }
    case "/desligar": {
      const lista = await d.banco.pcsDoChat(chat);
      if (lista.length === 0) return "Nenhum PC está ligado a este chat.";
      for (const pc of lista) await d.banco.atualizarPc(pc.id, { chat_id: null });
      return `Pronto, ${pcs(lista.length)} ${lista.length === 1 ? "não vai" : "não vão"} mais te avisar aqui.`;
    }
    case "/apagar": {
      const n = await d.banco.apagarPcsDoChat(chat);
      if (n === 0) return "Nenhum PC está ligado a este chat.";
      return `Apaguei ${pcs(n)} e tudo o que estava guardado ${n === 1 ? "dele" : "deles"}.`;
    }
    default:
      return AJUDA;
  }
}

async function webhookTelegram(req: Request, d: Deps): Promise<Response> {
  const segredo = req.headers.get("x-telegram-bot-api-secret-token") ?? "";
  if (!d.segredoWebhook || segredo !== d.segredoWebhook) return naoAutorizado();
  const corpo = await lerJson(req);
  const msg = corpo.message as { chat?: { id?: unknown }; text?: unknown } | undefined;
  const chat = msg?.chat?.id;
  if (typeof chat === "number" && typeof msg?.text === "string") {
    await d.tg.enviar(chat, await comandoDoBot(d, chat, msg.text));
  }
  return vazio(200);
}

export const ABANDONADO_MS = 30 * 24 * HORA_MS;

/** Tarefa periódica: apaga cadastros que nunca ligaram (ou desligaram) o Telegram e não dão sinal
 * há 30 dias. Se o PC voltar, o MU Macro se cadastra de novo sozinho. */
export async function limparAbandonados(d: Deps): Promise<number> {
  return d.banco.apagarAbandonados(d.agora() - ABANDONADO_MS);
}

/** Tarefa periódica: avisa uma vez quando um PC com vigia ligada para de dar sinal. */
export async function verificarSemSinal(d: Deps): Promise<number> {
  const lista = await d.banco.pcsSemSinal(d.agora() - SEM_SINAL_MS);
  for (const pc of lista) {
    await d.banco.atualizarPc(pc.id, { avisado_offline: true });
    await mandarAviso(d, pc, `⚠️ ${pc.nome} parou de dar sinal (MU Macro fechado, PC desligado ou sem internet).`);
  }
  return lista.length;
}
