// Banco e Telegram em memória para os testes.
import type { Banco, Deps, Pc, Telegram } from "../src/tipos";

export class BancoMemoria implements Banco {
  pcs = new Map<string, Pc>();
  codigos = new Map<string, { pcId: string; expira: number }>();
  pedidos = new Set<string>();
  async criarPc(pc: Pc) { this.pcs.set(pc.id, { ...pc }); }
  async pcPorId(id: string) { const p = this.pcs.get(id); return p ? { ...p } : null; }
  async atualizarPc(id: string, campos: Partial<Pc>) {
    const p = this.pcs.get(id);
    if (p) this.pcs.set(id, { ...p, ...campos });
  }
  async pcsDoChat(chat: number) { return [...this.pcs.values()].filter((p) => p.chat_id === chat).map((p) => ({ ...p })); }
  async pcsSemSinal(antesDe: number) {
    return [...this.pcs.values()].filter((p) => p.vigia_ligada && p.chat_id !== null && !p.avisado_offline
      && p.ultimo_sinal !== null && p.ultimo_sinal < antesDe).map((p) => ({ ...p }));
  }
  async apagarAbandonados(antesDe: number) {
    let n = 0;
    for (const [id, p] of this.pcs) if (p.chat_id === null && (p.ultimo_sinal ?? p.criado) < antesDe) { this.pcs.delete(id); n++; }
    return n;
  }
  async apagarPcsDoChat(chat: number) {
    let n = 0;
    for (const [id, p] of this.pcs) if (p.chat_id === chat) { this.pcs.delete(id); n++; }
    for (const [c, v] of this.codigos) if (!this.pcs.has(v.pcId)) this.codigos.delete(c);
    for (const id of this.pedidos) if (!this.pcs.has(id)) this.pedidos.delete(id);
    return n;
  }
  async salvarCodigo(codigo: string, pcId: string, expira: number) { this.codigos.set(codigo, { pcId, expira }); }
  async usarCodigo(codigo: string, agora: number) {
    const c = this.codigos.get(codigo);
    if (!c) return null;
    this.codigos.delete(codigo);
    return c.expira > agora ? c.pcId : null;
  }
  async pedirPrint(pcIds: string[]) { for (const id of pcIds) this.pedidos.add(id); }
  async usarPedidoPrint(pcId: string) { return this.pedidos.delete(pcId); }
  mobs = ["Hydra", "Red Dragon"];
  async mobsEvento() { return this.mobs; }
}

export class TelegramMemoria implements Telegram {
  enviadas: { chat: number; texto: string }[] = [];
  fotos: { chat: number; legenda: string; bytes: number }[] = [];
  async enviar(chat: number, texto: string) { this.enviadas.push({ chat, texto }); }
  async enviarFoto(chat: number, foto: Uint8Array, legenda: string) { this.fotos.push({ chat, legenda, bytes: foto.length }); }
}

export function deps(): Deps & { banco: BancoMemoria; tg: TelegramMemoria; relogio: { t: number } } {
  const relogio = { t: 1_000_000 };
  let n = 0;
  return {
    banco: new BancoMemoria(),
    tg: new TelegramMemoria(),
    agora: () => relogio.t,
    relogio,
    botNome: "MuMacroBot",
    segredoWebhook: "segredo",
    podeCadastrar: async () => true,
    aleatorio: (bytes: number) => (++n).toString(16).padStart(bytes * 2, "0"),
  };
}

export function pedido(metodo: string, rota: string, corpo?: unknown, auth?: string, headers: Record<string, string> = {}) {
  const h: Record<string, string> = { "content-type": "application/json", ...headers };
  if (auth) h.authorization = `Bearer ${auth}`;
  return new Request(`https://srv.test${rota}`, { method: metodo, headers: h, body: corpo === undefined ? undefined : JSON.stringify(corpo) });
}
