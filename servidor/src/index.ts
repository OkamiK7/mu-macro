// Ponto de entrada do Worker: liga a lógica ao D1 e à API do Telegram.
import { limparAbandonados, tratar, verificarSemSinal } from "./logica";
import type { Banco, Deps, Pc, Telegram } from "./tipos";

export interface Env {
  DB: D1Database;
  TELEGRAM_TOKEN: string;
  SEGREDO_WEBHOOK: string;
  BOT_NOME: string;
  /** Rate Limiting da Cloudflare para cadastros novos (veja wrangler.toml). */
  LIMITE_CADASTRO?: { limit(o: { key: string }): Promise<{ success: boolean }> };
}

type Linha = Record<string, unknown>;

function paraPc(l: Linha): Pc {
  return {
    id: String(l.id),
    chave_hash: String(l.chave_hash),
    nome: String(l.nome),
    chat_id: l.chat_id === null ? null : Number(l.chat_id),
    criado: Number(l.criado),
    ultimo_sinal: l.ultimo_sinal === null ? null : Number(l.ultimo_sinal),
    vigia_ligada: Number(l.vigia_ligada) === 1,
    janelas: Number(l.janelas),
    avisado_offline: Number(l.avisado_offline) === 1,
    hora_inicio: Number(l.hora_inicio),
    hora_contagem: Number(l.hora_contagem),
    descartados: Number(l.descartados),
  };
}

const COLUNAS = new Set([
  "chave_hash", "nome", "chat_id", "ultimo_sinal", "vigia_ligada", "janelas",
  "avisado_offline", "hora_inicio", "hora_contagem", "descartados",
]);

const paraBanco = (v: unknown) => (typeof v === "boolean" ? (v ? 1 : 0) : v);

export class BancoD1 implements Banco {
  constructor(private db: D1Database) {}

  async criarPc(pc: Pc): Promise<void> {
    await this.db
      .prepare(
        "INSERT INTO pcs (id, chave_hash, nome, chat_id, criado, ultimo_sinal, vigia_ligada, janelas, avisado_offline, hora_inicio, hora_contagem, descartados) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
      )
      .bind(pc.id, pc.chave_hash, pc.nome, pc.chat_id, pc.criado, pc.ultimo_sinal,
        paraBanco(pc.vigia_ligada), pc.janelas, paraBanco(pc.avisado_offline),
        pc.hora_inicio, pc.hora_contagem, pc.descartados)
      .run();
  }

  async pcPorId(id: string): Promise<Pc | null> {
    const l = await this.db.prepare("SELECT * FROM pcs WHERE id = ?").bind(id).first<Linha>();
    return l ? paraPc(l) : null;
  }

  async atualizarPc(id: string, campos: Partial<Pc>): Promise<void> {
    const nomes = Object.keys(campos).filter((c) => COLUNAS.has(c));
    if (nomes.length === 0) return;
    const sets = nomes.map((c) => `${c} = ?`).join(", ");
    const valores = nomes.map((c) => paraBanco((campos as Record<string, unknown>)[c]));
    await this.db.prepare(`UPDATE pcs SET ${sets} WHERE id = ?`).bind(...valores, id).run();
  }

  async pcsDoChat(chat: number): Promise<Pc[]> {
    const r = await this.db.prepare("SELECT * FROM pcs WHERE chat_id = ? ORDER BY criado").bind(chat).all<Linha>();
    return r.results.map(paraPc);
  }

  async pcsSemSinal(antesDe: number): Promise<Pc[]> {
    const r = await this.db
      .prepare(
        "SELECT * FROM pcs WHERE vigia_ligada = 1 AND avisado_offline = 0 AND chat_id IS NOT NULL AND ultimo_sinal IS NOT NULL AND ultimo_sinal < ?",
      )
      .bind(antesDe)
      .all<Linha>();
    return r.results.map(paraPc);
  }

  async apagarPcsDoChat(chat: number): Promise<number> {
    const ids = (await this.db.prepare("SELECT id FROM pcs WHERE chat_id = ?").bind(chat).all<Linha>()).results.map((l) => String(l.id));
    if (ids.length === 0) return 0;
    const marcas = ids.map(() => "?").join(", ");
    await this.db.batch([
      this.db.prepare(`DELETE FROM codigos WHERE pc_id IN (${marcas})`).bind(...ids),
      this.db.prepare(`DELETE FROM pedidos_print WHERE pc_id IN (${marcas})`).bind(...ids),
      this.db.prepare(`DELETE FROM pcs WHERE id IN (${marcas})`).bind(...ids),
    ]);
    return ids.length;
  }

  async apagarAbandonados(antesDe: number): Promise<number> {
    const abandonados = "SELECT id FROM pcs WHERE chat_id IS NULL AND COALESCE(ultimo_sinal, criado) < ?";
    const r = await this.db.batch([
      this.db.prepare(`DELETE FROM codigos WHERE pc_id IN (${abandonados})`).bind(antesDe),
      this.db.prepare(`DELETE FROM pedidos_print WHERE pc_id IN (${abandonados})`).bind(antesDe),
      this.db.prepare(`DELETE FROM pcs WHERE id IN (${abandonados})`).bind(antesDe),
    ]);
    return r[2].meta.changes ?? 0;
  }

  async salvarCodigo(codigo: string, pcId: string, expira: number): Promise<void> {
    await this.db
      .prepare("INSERT OR REPLACE INTO codigos (codigo, pc_id, expira) VALUES (?, ?, ?)")
      .bind(codigo, pcId, expira)
      .run();
  }

  async usarCodigo(codigo: string, agora: number): Promise<string | null> {
    const l = await this.db.prepare("DELETE FROM codigos WHERE codigo = ? RETURNING pc_id, expira").bind(codigo).first<Linha>();
    await this.db.prepare("DELETE FROM codigos WHERE expira < ?").bind(agora).run();
    if (!l || Number(l.expira) < agora) return null;
    return String(l.pc_id);
  }

  async pedirPrint(pcIds: string[], agora: number): Promise<void> {
    if (pcIds.length === 0) return;
    await this.db.batch(pcIds.map((id) =>
      this.db.prepare("INSERT OR REPLACE INTO pedidos_print (pc_id, pedido) VALUES (?, ?)").bind(id, agora)));
  }

  async usarPedidoPrint(pcId: string): Promise<boolean> {
    const l = await this.db.prepare("DELETE FROM pedidos_print WHERE pc_id = ? RETURNING pc_id").bind(pcId).first<Linha>();
    return l !== null;
  }

  async mobsEvento(): Promise<string[]> {
    const r = await this.db.prepare("SELECT nome FROM mobs_evento ORDER BY nome").all<{ nome: string }>();
    return r.results.map((l) => l.nome);
  }
}

export class TelegramApi implements Telegram {
  constructor(private token: string) {}

  async enviar(chat: number, texto: string): Promise<void> {
    const r = await fetch(`https://api.telegram.org/bot${this.token}/sendMessage`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ chat_id: chat, text: texto }),
    });
    if (!r.ok) console.log(`telegram respondeu ${r.status}`);
  }

  async enviarFoto(chat: number, foto: Uint8Array, legenda: string): Promise<void> {
    const f = new FormData();
    f.append("chat_id", String(chat));
    f.append("caption", legenda.slice(0, 1000));
    f.append("photo", new Blob([foto], { type: "image/jpeg" }), "print.jpg");
    const r = await fetch(`https://api.telegram.org/bot${this.token}/sendPhoto`, { method: "POST", body: f });
    if (!r.ok) {
      console.log(`telegram recusou a foto: ${r.status}`);
      await this.enviar(chat, `${legenda}\n(o print não foi enviado)`);
    }
  }
}

function aleatorio(bytes: number): string {
  const b = crypto.getRandomValues(new Uint8Array(bytes));
  return [...b].map((x) => x.toString(16).padStart(2, "0")).join("");
}

function deps(env: Env): Deps {
  return {
    banco: new BancoD1(env.DB),
    tg: new TelegramApi(env.TELEGRAM_TOKEN),
    agora: () => Date.now(),
    botNome: env.BOT_NOME,
    segredoWebhook: env.SEGREDO_WEBHOOK,
    podeCadastrar: async (ip) => (env.LIMITE_CADASTRO ? (await env.LIMITE_CADASTRO.limit({ key: ip })).success : true),
    aleatorio,
  };
}

export default {
  fetch(req: Request, env: Env): Promise<Response> {
    return tratar(req, deps(env));
  },
  async scheduled(_c: ScheduledController, env: Env, ctx: ExecutionContext): Promise<void> {
    ctx.waitUntil(Promise.all([verificarSemSinal(deps(env)), limparAbandonados(deps(env))]).then(() => undefined));
  },
} satisfies ExportedHandler<Env>;
