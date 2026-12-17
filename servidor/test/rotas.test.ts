import { describe, expect, it } from "vitest";
import { tratar } from "../src/logica";
import { deps, pedido } from "./memoria";

async function criar(d: ReturnType<typeof deps>, nome = "PC da sala") {
  const r = await tratar(pedido("POST", "/pcs", { nome }), d);
  const j = (await r.json()) as { id: string; chave: string };
  return { r, auth: `${j.id}.${j.chave}`, id: j.id };
}

async function ligarTelegram(d: ReturnType<typeof deps>, id: string, chat = 555) {
  await d.banco.atualizarPc(id, { chat_id: chat });
}

describe("rotas do PC", () => {
  it("cria_pc_e_devolve_chave", async () => {
    const d = deps();
    const { r, id } = await criar(d);
    expect(r.status).toBe(201);
    const pc = await d.banco.pcPorId(id);
    expect(pc?.nome).toBe("PC da sala");
    expect(pc?.chave_hash).toMatch(/^[0-9a-f]{64}$/);
  });

  it("chave_errada_recusa", async () => {
    const d = deps();
    const { id } = await criar(d);
    for (const auth of [`${id}.errada`, "nada", undefined]) {
      const r = await tratar(pedido("GET", "/pcs/eu", undefined, auth), d);
      expect(r.status).toBe(401);
      expect(await r.json()).toEqual({ erro: "nao_autorizado" });
    }
  });

  it("eu_diz_se_telegram_ligado", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    let r = await tratar(pedido("GET", "/pcs/eu", undefined, auth), d);
    expect(await r.json()).toEqual({ nome: "PC da sala", telegram_ligado: false, print_pedido: false });
    await ligarTelegram(d, id);
    r = await tratar(pedido("GET", "/pcs/eu", undefined, auth), d);
    expect(await r.json()).toEqual({ nome: "PC da sala", telegram_ligado: true, print_pedido: false });
  });

  it("evento_com_foto_manda_foto_com_legenda", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    const r = await tratar(pedido("POST", "/eventos", { tipo: "morreu", janela: "MU 1", foto: "AQID" }, auth), d);
    expect(r.status).toBe(202);
    expect(d.tg.fotos).toEqual([{ chat: 555, legenda: "💀 PC da sala: o personagem do MU 1 morreu.", bytes: 3 }]);
    expect(d.tg.enviadas).toEqual([]);
  });

  it("morte_diz_se_foi_player_boss_ou_mob_do_spot", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    const morte = (extra: Record<string, unknown>) => tratar(pedido("POST", "/eventos", { tipo: "morreu", janela: "MU 1", personagem: "KamiK", ...extra }, auth), d);
    await morte({ causa: "player", matador: "XiTeR", mapa: "Kanturu" });
    await morte({ causa: "mob", matador: "Hydra" });
    await morte({ causa: "spot", matador: "mobs do spot", mapa: "Karutan" });
    expect(d.tg.enviadas.map((m) => m.texto)).toEqual([
      "💀 PC da sala: KamiK foi morto pelo player XiTeR em Kanturu.",
      "💀 PC da sala: KamiK foi morto pelo boss/mob de evento Hydra.",
      "💀 PC da sala: KamiK morreu para os mobs do spot em Karutan.",
    ]);
  });

  it("pc_baixa_a_lista_de_bosses_e_mobs_de_evento", async () => {
    const d = deps();
    const { auth } = await criar(d);
    expect((await tratar(pedido("GET", "/mobs-evento"), d)).status).toBe(401);
    const r = await tratar(pedido("GET", "/mobs-evento", undefined, auth), d);
    expect(await r.json()).toEqual({ nomes: ["Hydra", "Red Dragon"] });
  });

  it("print_com_imagem_antiga_diz_a_hora_e_o_motivo", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    await tratar(pedido("POST", "/eventos", { tipo: "print", janela: "MU 1", foto: "AQID", motivo: "janela minimizada", antiga: "20:41" }, auth), d);
    await tratar(pedido("POST", "/eventos", { tipo: "print", janela: "MU 2", foto: "AQID", antiga: "nao e hora" }, auth), d);
    expect(d.tg.fotos.map((f) => f.legenda)).toEqual([
      "📸 PC da sala: MU 1 (imagem das 20:41; agora: janela minimizada).",
      "📸 PC da sala: MU 2",
    ]);
  });

  it("foto_invalida_vira_so_texto", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    await tratar(pedido("POST", "/eventos", { tipo: "morreu", janela: "MU 1", foto: "%%%" }, auth), d);
    expect(d.tg.fotos).toEqual([]);
    expect(d.tg.enviadas.at(-1)?.texto).toBe("💀 PC da sala: o personagem do MU 1 morreu.");
  });

  it("print_sem_janela_e_sem_imagem_avisam_em_texto", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    await tratar(pedido("POST", "/eventos", { tipo: "print" }, auth), d);
    await tratar(pedido("POST", "/eventos", { tipo: "print", janela: "MU 2" }, auth), d);
    await tratar(pedido("POST", "/eventos", { tipo: "print", janela: "MU 3", motivo: "o Windows não deixou tirar o print" }, auth), d);
    expect(d.tg.enviadas.map((m) => m.texto)).toEqual([
      "📸 PC da sala: nenhuma janela do MU aberta.",
      "📸 PC da sala: MU 2 sem imagem (minimizada?).",
      "📸 PC da sala: MU 3 sem imagem (o Windows não deixou tirar o print).",
    ]);
  });

  it("codigo_gera_link_do_bot", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    const r = await tratar(pedido("POST", "/pcs/codigo", {}, auth), d);
    const j = (await r.json()) as { codigo: string; link: string };
    expect(j.codigo).toMatch(/^[0-9A-F]{8}$/);
    expect(j.link).toBe(`https://t.me/MuMacroBot?start=${j.codigo}`);
    expect(await d.banco.usarCodigo(j.codigo, d.agora())).toBe(id);
  });

  it("evento_sem_telegram_da_409", async () => {
    const d = deps();
    const { auth } = await criar(d);
    const r = await tratar(pedido("POST", "/eventos", { tipo: "teste" }, auth), d);
    expect(r.status).toBe(409);
    expect(await r.json()).toEqual({ erro: "telegram_nao_ligado" });
  });

  it("evento_manda_mensagem", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    expect((await tratar(pedido("POST", "/eventos", { tipo: "janela_fechada", janela: "MU 2" }, auth), d)).status).toBe(202);
    expect((await tratar(pedido("POST", "/eventos", { tipo: "tela_parada", janela: "MU 1", minutos: 3 }, auth), d)).status).toBe(202);
    expect((await tratar(pedido("POST", "/eventos", { tipo: "morreu", janela: "MU 3" }, auth), d)).status).toBe(202);
    expect((await tratar(pedido("POST", "/eventos", { tipo: "teste" }, auth), d)).status).toBe(202);
    expect(d.tg.enviadas.map((m) => m.texto)).toEqual([
      "🔴 PC da sala: a janela MU 2 do MU fechou.",
      "🟠 PC da sala: a tela do MU 1 está parada há 3 min.",
      "💀 PC da sala: o personagem do MU 3 morreu.",
      "🔔 PC da sala: teste do MU Macro. Os alertas estão chegando.",
    ]);
    expect(d.tg.enviadas.every((m) => m.chat === 555)).toBe(true);
  });

  it("evento_desconhecido_da_400", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    expect((await tratar(pedido("POST", "/eventos", { tipo: "outro" }, auth), d)).status).toBe(400);
  });

  it("limite_de_300_por_hora_sem_contar_o_print", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    for (let i = 0; i < 305; i++) await tratar(pedido("POST", "/eventos", { tipo: "teste" }, auth), d);
    expect(d.tg.enviadas.length).toBe(300);
    expect((await d.banco.pcPorId(id))?.descartados).toBe(5);
    await tratar(pedido("POST", "/eventos", { tipo: "print", janela: "MU 1" }, auth), d);
    expect(d.tg.enviadas.length).toBe(301);
    d.relogio.t += 3_600_000;
    await tratar(pedido("POST", "/eventos", { tipo: "teste" }, auth), d);
    expect(d.tg.enviadas.length).toBe(302);
  });

  it("sinal_guarda_e_depois_de_offline_avisa_que_voltou", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await ligarTelegram(d, id);
    let r = await tratar(pedido("POST", "/sinal", { janelas: 3, vigia_ligada: true }, auth), d);
    expect(r.status).toBe(204);
    let pc = await d.banco.pcPorId(id);
    expect([pc?.ultimo_sinal, pc?.janelas, pc?.vigia_ligada]).toEqual([d.agora(), 3, true]);
    expect(d.tg.enviadas.length).toBe(0);
    await d.banco.atualizarPc(id, { avisado_offline: true });
    r = await tratar(pedido("POST", "/sinal", { janelas: 3, vigia_ligada: true }, auth), d);
    expect(d.tg.enviadas.map((m) => m.texto)).toEqual(["✅ PC da sala voltou a dar sinal."]);
    pc = await d.banco.pcPorId(id);
    expect(pc?.avisado_offline).toBe(false);
  });

  it("sinal_muda_o_nome_do_pc", async () => {
    const d = deps();
    const { auth, id } = await criar(d);
    await tratar(pedido("POST", "/sinal", { janelas: 1, vigia_ligada: true, nome: "PC do quarto" }, auth), d);
    expect((await d.banco.pcPorId(id))?.nome).toBe("PC do quarto");
    // Nome vazio ou comprido demais não muda nada.
    await tratar(pedido("POST", "/sinal", { janelas: 1, vigia_ligada: true, nome: "  " }, auth), d);
    await tratar(pedido("POST", "/sinal", { janelas: 1, vigia_ligada: true, nome: "x".repeat(41) }, auth), d);
    await tratar(pedido("POST", "/sinal", { janelas: 1, vigia_ligada: true }, auth), d);
    expect((await d.banco.pcPorId(id))?.nome).toBe("PC do quarto");
  });

  it("cadastro_tem_limite_por_endereco", async () => {
    const d = deps();
    const vistos: string[] = [];
    d.podeCadastrar = async (ip) => { vistos.push(ip); return false; };
    const r = await tratar(pedido("POST", "/pcs", { nome: "PC" }, undefined, { "cf-connecting-ip": "1.2.3.4" }), d);
    expect(r.status).toBe(429);
    expect(vistos).toEqual(["1.2.3.4"]);
  });

  it("nome_vazio_recusa", async () => {
    const d = deps();
    expect((await criar(d, "  ")).r.status).toBe(400);
    expect((await criar(d, "x".repeat(41))).r.status).toBe(400);
  });

  it("rota_desconhecida_da_404", async () => {
    const d = deps();
    expect((await tratar(pedido("GET", "/nada"), d)).status).toBe(404);
  });
});
