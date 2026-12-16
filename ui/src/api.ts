// Tipos espelhados do Rust (mu_macro_core e src-tauri) e chamadas ao programa.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Recurso = "Hp" | "Sd" | "Mana";
export type Botao = "Esquerdo" | "Direito";
export type Passo =
  | { tipo: "Tecla"; tecla: string; espera_ms: number }
  | { tipo: "Clique"; botao: Botao; espera_ms: number }
  | { tipo: "Esperar"; ms: number };
export type ModoCombo = "Segurar" | "Alternar";

export interface Combo { passos: Passo[]; modo: ModoCombo; gatilho: string }
export interface RegraPocao { recurso: Recurso; ligado: boolean; limite_pct: number; tecla: string; espera_min_ms: number }
export interface Pocoes { regras: RegraPocao[]; gatilho: string; queda_brusca_pct: number }
export interface Atalhos { parar_tudo: string; proximo_perfil: string }
export interface Perfil { nome: string; combo: Combo; pocoes: Pocoes; atalhos: Atalhos }
export interface Barra { recurso: Recurso; topo: [number, number]; fundo: [number, number] }
export interface Calibracao { largura: number; altura: number; barras: Barra[] }
export interface FiltroJanela { exe_contem: string; titulo_contem: string }
export interface Alertas { ligado: boolean; minutos_parada: number; nome_pc: string }
export type Regiao = [number, number, number, number];
export interface Glifo { digito: string; w: number; h: number; bits: boolean[] }
export interface NumeroHp { largura: number; altura: number; regiao: Regiao | null; digitos: Glifo[] }
export interface NumeroAprendido { lido: number | null; numero_hp: NumeroHp }
export interface Config {
  versao: number;
  perfis: Perfil[];
  perfil_ativo: number;
  janela: FiltroJanela;
  max_teclas_por_seg: number;
  segurar_tecla_ms: number;
  calibracoes: Calibracao[];
  alertas: Alertas;
  numero_hp: NumeroHp | null;
}

export interface Niveis { hp: number | null; sd: number | null; mana: number | null }
export interface Estado { combo_ativo: boolean; pocoes_ativas: boolean; perfil_ativo: number; pausado: boolean }
export interface EstadoUi { estado: Estado; niveis: Niveis; mu_encontrado: boolean; aviso_admin: boolean }
export interface PrintMu { png_base64: string; largura: number; altura: number }

export type SituacaoJanela = "Ok" | "Parada" | "Minimizada" | "Morto";
export interface EstadoJanela { nome: string; situacao: SituacaoJanela; hp: number | null }
export interface EstadoAlertas {
  ligado: boolean;
  telegram_ligado: boolean | null;
  janelas: EstadoJanela[];
  pendentes: number;
  erro: string | null;
}

export const NOME_RECURSO: Record<Recurso, string> = { Hp: "HP", Sd: "SD", Mana: "Mana" };

export const lerConfig = () => invoke<Config>("ler_config");
export const gravarConfig = (cfg: Config) => invoke<void>("gravar_config", { cfg });
export const printDoMu = () => invoke<PrintMu>("print_do_mu");
export const aprenderNumero = (regiao: Regiao, valor: string, ehHp: boolean) =>
  invoke<NumeroAprendido>("aprender_numero", { regiao, valor, ehHp });
export const lerEstado = () => invoke<EstadoUi>("estado");
export const aoMudarEstado = (f: (e: EstadoUi) => void) => listen<EstadoUi>("estado", (ev) => f(ev.payload));
export const lerEstadoAlertas = () => invoke<EstadoAlertas>("estado_alertas");
export const aoMudarAlertas = (f: (e: EstadoAlertas) => void) => listen<EstadoAlertas>("alertas", (ev) => f(ev.payload));
export const ligarTelegram = () => invoke<string>("ligar_telegram");
export const mandarTeste = () => invoke<void>("mandar_teste");
export const abrirPastaPrints = () => invoke<void>("abrir_pasta_prints");
