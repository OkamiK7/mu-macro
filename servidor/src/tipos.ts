// Tipos do servidor de alertas do MU Macro.

export interface Pc {
  id: string;
  chave_hash: string;
  nome: string;
  chat_id: number | null;
  criado: number;
  ultimo_sinal: number | null;
  vigia_ligada: boolean;
  janelas: number;
  avisado_offline: boolean;
  hora_inicio: number;
  hora_contagem: number;
  descartados: number;
}

export interface Banco {
  criarPc(pc: Pc): Promise<void>;
  pcPorId(id: string): Promise<Pc | null>;
  atualizarPc(id: string, campos: Partial<Pc>): Promise<void>;
  pcsDoChat(chat: number): Promise<Pc[]>;
  /** PCs com vigia ligada, Telegram ligado, ainda não avisados e com último sinal antes de `antesDe`. */
  pcsSemSinal(antesDe: number): Promise<Pc[]>;
  apagarPcsDoChat(chat: number): Promise<number>;
  /** Apaga os PCs sem Telegram ligado e sem sinal (ou criados) antes de `antesDe`. */
  apagarAbandonados(antesDe: number): Promise<number>;
  salvarCodigo(codigo: string, pcId: string, expira: number): Promise<void>;
  /** Apaga o código e devolve o PC dele, se ainda vale. */
  usarCodigo(codigo: string, agora: number): Promise<string | null>;
  /** O dono mandou /print: guarda o pedido para cada PC buscar. */
  pedirPrint(pcIds: string[], agora: number): Promise<void>;
  /** Apaga o pedido de print do PC e diz se havia um. */
  usarPedidoPrint(pcId: string): Promise<boolean>;
  /** Nomes dos bosses e mobs de evento (tabela mobs_evento). */
  mobsEvento(): Promise<string[]>;
}

export interface Telegram {
  enviar(chat: number, texto: string): Promise<void>;
  /** Foto (JPEG) com legenda; se o Telegram recusar a foto, manda só o texto. */
  enviarFoto(chat: number, foto: Uint8Array, legenda: string): Promise<void>;
}

export interface Deps {
  banco: Banco;
  tg: Telegram;
  agora: () => number;
  botNome: string;
  segredoWebhook: string;
  /** Limite de cadastros novos por endereço (Rate Limiting da Cloudflare). */
  podeCadastrar: (ip: string) => Promise<boolean>;
  /** Texto hexadecimal com `bytes` bytes aleatórios. */
  aleatorio: (bytes: number) => string;
}
