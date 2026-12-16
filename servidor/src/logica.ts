// Regras do servidor de alertas, sem nada da Cloudflare: o banco e o Telegram chegam por `Deps`.
import type { Deps, Pc } from "./tipos";

export const LIMITE_POR_HORA = 30;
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
export async function mandarAviso(d: Deps, pc: Pc, texto: string): Promise<boolean> {
  if (pc.chat_id === null) return false;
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
  await d.tg.enviar(pc.chat_id, texto);
  return true;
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
    case "teste":
      return `🔔 ${pc.nome}: teste do MU Macro. Os alertas estão chegando.`;
    default:
      return null;
  }
}

async function rotasDoPc(req: Request, d: Deps, rota: string): Promise<Response> {
  const pc = await autenticar(req, d);
  if (!pc) return naoAutorizado();

  if (req.method === "GET" && rota === "/pcs/eu") {
    return json({ nome: pc.nome, telegram_ligado: pc.chat_id !== null });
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
    await d.banco.atualizarPc(pc.id, { ultimo_sinal: d.agora(), janelas, vigia_ligada, avisado_offline: false });
    if (voltou) await mandarAviso(d, pc, `✅ ${pc.nome} voltou a dar sinal.`);
    return vazio(204);
  }
  if (req.method === "POST" && rota === "/eventos") {
    const texto = textoDoEvento(pc, await lerJson(req));
    if (!texto) return json({ erro: "evento_invalido" }, 400);
    if (pc.chat_id === null) return json({ erro: "telegram_nao_ligado" }, 409);
    await mandarAviso(d, pc, texto);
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
    const id = d.aleatorio(9);
    const chave = d.aleatorio(24);
    await d.banco.criarPc({
      id, chave_hash: await sha256(chave), nome, chat_id: null, criado: d.agora(), ultimo_sinal: null,
      vigia_ligada: false, janelas: 0, avisado_offline: false, hora_inicio: 0, hora_contagem: 0, descartados: 0,
    });
    return json({ id, chave }, 201);
  }
  if (rota === "/pcs/eu" || rota === "/pcs/codigo" || rota === "/sinal" || rota === "/eventos") {
    return rotasDoPc(req, d, rota);
  }
  return json({ erro: "nao_encontrado" }, 404);
}
