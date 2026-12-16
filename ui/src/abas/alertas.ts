// Aba Alertas: vigia todas as janelas do MU e avisa no Telegram quando uma cai.
import { Config, EstadoAlertas, SituacaoJanela, abrirPastaPrints, ligarTelegram, mandarTeste } from "../api";
import { caixa, campoNumero, campoTexto, el, mensagem, rotulo, salvar } from "../ui";

const SITUACAO: Record<SituacaoJanela, string> = {
  Ok: "OK",
  Parada: "Tela parada",
  Minimizada: "Minimizada (não dá para ler)",
  Morto: "Morreu (avisado no Telegram)",
};

function textoTelegram(e: EstadoAlertas | null): string {
  if (!e || e.telegram_ligado === null) return "Ainda não sei. Ligue a vigia para conferir.";
  return e.telegram_ligado ? "Ligado" : "Não ligado";
}

// Fora da função: a aba é redesenhada a cada estado novo e o código precisa continuar na tela.
let codigoAtual: { comando: string; bot: string; ate: number } | null = null;
const VALIDADE_MS = 10 * 60_000; // igual ao CODIGO_MS do servidor

function cartaoCodigo(): HTMLElement | null {
  if (!codigoAtual || Date.now() > codigoAtual.ate) return null;
  const { comando, bot } = codigoAtual;
  const copiar = el("button", {
    onclick: async () => {
      try {
        await navigator.clipboard.writeText(comando);
        mensagem("Copiado.");
      } catch {
        mensagem("Não deu para copiar. Digite o comando no Telegram.", true);
      }
    },
  }, "Copiar");
  return el("div", {},
    el("p", {}, "Pelo celular: no Telegram, mande para o @", bot, ":"),
    el("div", { class: "linha" }, el("strong", {}, comando), copiar),
    el("p", { class: "dica" }, "O código vale 10 minutos."));
}

export function alertas(cfg: Config, estado: EstadoAlertas | null, redesenhar: () => void): HTMLElement {
  const mudar = async () => { await salvar(cfg); redesenhar(); };
  const al = cfg.alertas;

  const botaoTelegram = el("button", {
    onclick: async () => {
      botaoTelegram.disabled = true;
      try {
        const link = new URL(await ligarTelegram());
        codigoAtual = {
          comando: `/ligar ${link.searchParams.get("start") ?? ""}`,
          bot: link.pathname.slice(1),
          ate: Date.now() + VALIDADE_MS,
        };
        redesenhar();
        mensagem("Abri o Telegram. Aperte Começar (Start) no bot, ou use o código abaixo no celular.");
      } catch (e) {
        mensagem(String(e), true);
      } finally {
        botaoTelegram.disabled = false;
      }
    },
  }, estado?.telegram_ligado ? "Ligar outro Telegram" : "Ligar meu Telegram");

  const botaoTeste = el("button", {
    onclick: async () => {
      botaoTeste.disabled = true;
      try {
        await mandarTeste();
        mensagem("Teste enviado. Confira o Telegram.");
      } catch (e) {
        mensagem(String(e), true);
      } finally {
        botaoTeste.disabled = false;
      }
    },
  }, "Mandar teste");

  const janelas = estado?.janelas ?? [];
  // Com o cristal de HP calibrado, a vigia lê o HP em % por ele (veja janelas_mu.rs).
  const cristal = cfg.calibracoes.some((c) => c.barras.some((b) => b.recurso === "Hp"));
  return el("section", {},
    el("div", { class: "cartao" },
      el("h3", {}, "Vigia de desconexão"),
      rotulo("Vigiar as janelas do MU", caixa(al.ligado, (v) => { al.ligado = v; mudar(); })),
      rotulo("Avisar com a tela parada há (minutos)", campoNumero(al.minutos_parada, (v) => { al.minutos_parada = v; mudar(); }, 1, 30)),
      rotulo("Nome do PC no Telegram", campoTexto(al.nome_pc, (v) => { al.nome_pc = v; mudar(); }, "nome do Windows")),
      el("p", { class: "dica" },
        "Avisa quando uma janela do MU fecha, quando a imagem fica parada e quando este PC para de dar sinal. ",
        "A vigia só olha as janelas; quem aperta teclas continua sendo o combo, no MU da frente.")),
    el("div", { class: "cartao" },
      el("h3", {}, "Telegram"),
      el("p", {}, "Situação: ", el("strong", {}, textoTelegram(estado))),
      el("div", { class: "linha" }, botaoTelegram, botaoTeste),
      cartaoCodigo(),
      estado?.pendentes ? el("p", { class: "dica" }, `${estado.pendentes} aviso(s) esperando a conexão voltar.`) : null,
      estado?.erro ? el("p", { class: "erro" }, estado.erro) : null),
    el("div", { class: "cartao" },
      el("h3", {}, "Prints"),
      el("p", { class: "dica" },
        "Cada alerta chega no Telegram com o print da janela e fica guardado em Documentos\\MU Macro\\prints. ",
        "As mortes também vão para o relatorio_mortes.csv. No Telegram, /print pede o print de todas as janelas."),
      el("button", { onclick: () => abrirPastaPrints().catch((e) => mensagem(String(e), true)) }, "Abrir pasta dos prints")),
    el("div", { class: "cartao" },
      el("h3", {}, "Janelas vigiadas"),
      !al.ligado
        ? el("p", { class: "dica" }, "A vigia está desligada.")
        : janelas.length === 0
          ? el("p", { class: "dica" }, "Nenhuma janela do MU aberta agora.")
          : el("ul", {}, ...janelas.map((j) => el("li", {}, el("strong", {}, j.nome), ": ", SITUACAO[j.situacao],
            cristal ? ` · HP ${j.hp === null ? "sem leitura" : `${j.hp}%`}` : cfg.numero_hp?.regiao ? ` · HP ${j.hp ?? "sem leitura"}` : ""))),
      el("p", { class: "dica" }, "Janela minimizada não pode ser lida. Deixe o MU aberto, mesmo atrás de outras janelas.")));
}
