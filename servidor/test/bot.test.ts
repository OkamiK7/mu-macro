import { describe, expect, it } from "vitest";
import { ABANDONADO_MS, limparAbandonados, tratar, verificarSemSinal } from "../src/logica";
import { deps, pedido } from "./memoria";

type D = ReturnType<typeof deps>;

function mensagem(texto: string, chat = 777, segredo = "segredo") {
  return pedido("POST", "/telegram", { update_id: 1, message: { chat: { id: chat }, text: texto } }, undefined,
    segredo ? { "x-telegram-bot-api-secret-token": segredo } : {});
}

async function criarPc(d: D, nome = "PC da sala") {
  const r = await tratar(pedido("POST", "/pcs", { nome }), d);
  const j = (await r.json()) as { id: string; chave: string };
  return { id: j.id, auth: `${j.id}.${j.chave}` };
}

async function codigo(d: D, auth: string) {
  const r = await tratar(pedido("POST", "/pcs/codigo", {}, auth), d);
  return ((await r.json()) as { codigo: string }).codigo;
}

const ultima = (d: D) => d.tg.enviadas.at(-1)?.texto ?? "";

describe("bot do Telegram", () => {
  it("start_com_codigo_liga_o_chat", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    const r = await tratar(mensagem(`/start ${await codigo(d, auth)}`), d);
    expect(r.status).toBe(200);
    expect((await d.banco.pcPorId(id))?.chat_id).toBe(777);
    expect(ultima(d)).toBe("Pronto! \"PC da sala\" vai te avisar aqui.");
  });

  it("ligar_com_codigo_liga_o_chat", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    await tratar(mensagem(`/ligar ${(await codigo(d, auth)).toLowerCase()}`), d);
    expect((await d.banco.pcPorId(id))?.chat_id).toBe(777);
    expect(ultima(d)).toBe("Pronto! \"PC da sala\" vai te avisar aqui.");
  });

  it("ligar_sem_codigo_explica", async () => {
    const d = deps();
    await tratar(mensagem("/ligar"), d);
    expect(ultima(d)).toContain("Mande /ligar seguido do código");
  });

  it("codigo_usado_duas_vezes_falha", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    const c = await codigo(d, auth);
    await tratar(mensagem(`/start ${c}`), d);
    await tratar(mensagem(`/start ${c}`, 888), d);
    expect((await d.banco.pcPorId(id))?.chat_id).toBe(777);
    expect(ultima(d)).toContain("não vale mais");
  });

  it("codigo_expirado_falha", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    const c = await codigo(d, auth);
    d.relogio.t += 10 * 60_000 + 1;
    await tratar(mensagem(`/start ${c}`), d);
    expect((await d.banco.pcPorId(id))?.chat_id).toBeNull();
    expect(ultima(d)).toContain("não vale mais");
  });

  it("webhook_sem_segredo_recusa", async () => {
    const d = deps();
    expect((await tratar(mensagem("/status", 777, ""), d)).status).toBe(401);
    expect((await tratar(mensagem("/status", 777, "outro"), d)).status).toBe(401);
    expect(d.tg.enviadas.length).toBe(0);
  });

  it("status_lista_pcs", async () => {
    const d = deps();
    const { auth } = await criarPc(d);
    await tratar(mensagem(`/start ${await codigo(d, auth)}`), d);
    await tratar(pedido("POST", "/sinal", { janelas: 2, vigia_ligada: true }, auth), d);
    d.relogio.t += 4 * 60_000;
    await tratar(mensagem("/status"), d);
    expect(ultima(d)).toBe("Seus PCs:\n• PC da sala: último sinal há 4 min, 2 janelas, vigia ligada");
    await tratar(mensagem("/status", 999), d);
    expect(ultima(d)).toBe("Nenhum PC está ligado a este chat.");
  });

  it("print_pede_aos_pcs_e_o_pc_recebe_uma_vez", async () => {
    const d = deps();
    const { auth } = await criarPc(d);
    await tratar(mensagem("/print"), d);
    expect(ultima(d)).toBe("Nenhum PC está ligado a este chat.");
    await tratar(mensagem(`/ligar ${await codigo(d, auth)}`), d);
    await tratar(mensagem("/print"), d);
    expect(ultima(d)).toContain("Pedi o print das janelas do MU a 1 PC.");
    const eu = async () => ((await (await tratar(pedido("GET", "/pcs/eu", undefined, auth), d)).json()) as { print_pedido: boolean }).print_pedido;
    expect(await eu()).toBe(true);
    expect(await eu()).toBe(false);
  });

  it("desligar_tira_os_pcs_do_chat", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    await tratar(mensagem(`/start ${await codigo(d, auth)}`), d);
    await tratar(mensagem("/desligar"), d);
    expect((await d.banco.pcPorId(id))?.chat_id).toBeNull();
    expect(ultima(d)).toBe("Pronto, 1 PC não vai mais te avisar aqui.");
  });

  it("apagar_remove_tudo", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    await tratar(mensagem(`/start ${await codigo(d, auth)}`), d);
    await tratar(mensagem("/apagar"), d);
    expect(await d.banco.pcPorId(id)).toBeNull();
    expect(ultima(d)).toBe("Apaguei 1 PC e tudo o que estava guardado dele.");
  });

  it("texto_qualquer_recebe_ajuda", async () => {
    const d = deps();
    await tratar(mensagem("oi"), d);
    expect(ultima(d)).toContain("/status");
  });

  it("sem_sinal_avisa_uma_vez", async () => {
    const d = deps();
    const { id, auth } = await criarPc(d);
    await tratar(mensagem(`/start ${await codigo(d, auth)}`), d);
    await tratar(pedido("POST", "/sinal", { janelas: 1, vigia_ligada: true }, auth), d);
    d.relogio.t += 5 * 60_000;
    expect(await verificarSemSinal(d)).toBe(0);
    d.relogio.t += 2 * 60_000;
    expect(await verificarSemSinal(d)).toBe(1);
    expect(ultima(d)).toBe("⚠️ PC da sala parou de dar sinal (MU Macro fechado, PC desligado ou sem internet).");
    d.relogio.t += 5 * 60_000;
    expect(await verificarSemSinal(d)).toBe(0);
    expect((await d.banco.pcPorId(id))?.avisado_offline).toBe(true);
  });

  it("apaga_so_cadastro_sem_telegram_e_sem_sinal_ha_30_dias", async () => {
    const d = deps();
    const solto = await criarPc(d, "nunca ligou");
    const ligado = await criarPc(d, "ligado");
    await tratar(mensagem(`/start ${await codigo(d, ligado.auth)}`), d);
    d.relogio.t += ABANDONADO_MS - 1;
    expect(await limparAbandonados(d)).toBe(0);
    d.relogio.t += 2;
    expect(await limparAbandonados(d)).toBe(1);
    expect(await d.banco.pcPorId(solto.id)).toBeNull();
    expect(await d.banco.pcPorId(ligado.id)).not.toBeNull();
  });

  it("vigia_desligada_nao_avisa_sem_sinal", async () => {
    const d = deps();
    const { auth } = await criarPc(d);
    await tratar(mensagem(`/start ${await codigo(d, auth)}`), d);
    await tratar(pedido("POST", "/sinal", { janelas: 0, vigia_ligada: false }, auth), d);
    d.relogio.t += 60 * 60_000;
    expect(await verificarSemSinal(d)).toBe(0);
  });
});
