// Pequenos ajudantes de DOM e o salvar com mensagem.
import { Config, gravarConfig } from "./api";

type Filho = Node | string | null | undefined | false;

export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Partial<Record<string, unknown>> = {},
  ...filhos: Filho[]
): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k.startsWith("on") && typeof v === "function") e.addEventListener(k.slice(2), v as EventListener);
    else if (k === "class") e.className = String(v);
    else (e as unknown as Record<string, unknown>)[k] = v;
  }
  for (const f of filhos) if (f) e.append(f);
  return e;
}

export function campoTexto(valor: string, mudou: (v: string) => void, placeholder = ""): HTMLInputElement {
  return el("input", { type: "text", value: valor, placeholder, onchange: (ev: Event) => mudou((ev.target as HTMLInputElement).value.trim()) });
}

export function campoNumero(valor: number, mudou: (v: number) => void, min = 0, max = 100000): HTMLInputElement {
  return el("input", {
    type: "number", value: String(valor), min: String(min), max: String(max),
    onchange: (ev: Event) => {
      const n = Math.round(Number((ev.target as HTMLInputElement).value));
      mudou(Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : min);
    },
  });
}

export function caixa(marcado: boolean, mudou: (v: boolean) => void): HTMLInputElement {
  return el("input", { type: "checkbox", checked: marcado, onchange: (ev: Event) => mudou((ev.target as HTMLInputElement).checked) });
}

export function rotulo(texto: string, ...filhos: Filho[]): HTMLLabelElement {
  return el("label", { class: "rotulo" }, el("span", {}, texto), ...filhos);
}

export function mensagem(texto: string, erro = false) {
  const m = document.getElementById("mensagem")!;
  m.textContent = texto;
  m.className = erro ? "erro" : "ok";
  m.hidden = false;
  window.setTimeout(() => (m.hidden = true), erro ? 6000 : 2000);
}

/** Valida e grava. Devolve true se gravou. */
export async function salvar(cfg: Config): Promise<boolean> {
  try {
    await gravarConfig(cfg);
    mensagem("Salvo");
    return true;
  } catch (e) {
    mensagem(String(e), true);
    return false;
  }
}

export const DICA_TECLAS = "Ex.: 1, Q, F5, Num3, Ctrl+F7, X1, X2";
