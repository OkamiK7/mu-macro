# MU Macro: design da primeira versão

Data: 2026-12-16. Nome "MU Macro" é provisório (escolha minha, troca fácil).

## Para que serve
Um macro próprio para o Last MU (PvP), parecido por fora com o MuMaster, para o uso do próprio dono por enquanto.
É um programa novo e separado do MU Alerta e do Auto Clicker (nada importado deles; só as ideias).
Precisa já nascer pronto para se atualizar sozinho. Vender no futuro é possível, mas não faz parte desta versão.

## O que entra na versão 1
1. **Combo**: uma lista de passos que se repete. Cada passo é apertar uma tecla, clicar (direito ou esquerdo, na posição atual do mouse) ou esperar N ms.
   Cada passo tem sua espera. Dois modos: segurar (roda enquanto o botão/tecla está apertado) ou alternar (aperta uma vez liga, outra vez desliga).
2. **Poções**: lê na tela quanto está cheio o HP, o SD e a Mana. Para cada um: ligado/desligado, limite em %, tecla da poção, espera mínima entre usos.
   Quando mais de um está abaixo do limite, usa a ordem de prioridade definida (padrão: HP, SD, Mana). Ao detectar queda brusca de HP, pula a espera de prioridade e toma HP na hora.
3. **Calibração**: uma tela que tira um print do MU da frente; o usuário marca topo e fundo de cada bola/barra (HP, SD, Mana).
   A leitura mede a altura do "líquido" colorido entre os dois pontos, como o MU Alerta faz com a bola de HP (amostras numa linha, conta as de cor viva).
   Calibração guardada por resolução da janela.
4. **Atalhos**: botões laterais do mouse (X1, X2) e teclas configuráveis para ligar/desligar combo, ligar/desligar poções e trocar de perfil. Tecla de parada geral (padrão F12).
5. **Perfis**: vários perfis (um por personagem/classe), cada um com seu combo, poções e atalhos. Salvos em JSON em %APPDATA%\MU Macro\.
6. **Segurança**: só aperta teclas quando a janela da frente é o MU (identificado pelo nome do .exe e/ou parte do título, configurável). Se o MU sai da frente, pausa tudo na hora.
   Limite de teclas por segundo para não virar loop descontrolado. Parada geral sempre funciona.
7. **Atualização automática**: ao abrir, confere se há versão nova; se houver, pergunta e instala. Usa o atualizador oficial do Tauri, com atualização assinada (a chave fica só com o dono), publicada em GitHub Releases.

## Fora da versão 1
- Vários clientes ao mesmo tempo e teclas para janelas por trás (decidido: só o MU da frente).
- Calculadora de espera pelo ping (fica para a v2).
- AG.
- Licença, teste grátis, site.
- Qualquer leitura da memória do jogo, injeção, mexer em arquivos do jogo ou na comunicação com o servidor. O programa só lê pixels da tela e aperta teclas/mouse como uma pessoa.

## O que seria um fracasso mesmo funcionando
- Continuar apertando teclas com o MU fora da frente ou depois de mandar parar.
- Gastar poção sem precisar (leitura errada que acha que o HP está baixo).
- Pesar no PC com vários MUs abertos.

## Restrições
- Windows 10/11, 64 bits. Tela com zoom do Windows (125%, 150%) tem que funcionar (programa ciente de DPI).
- Teclas e cliques via SendInput, com scancode, que é o caminho que jogos DirectX aceitam.
- Se o MU roda como administrador, o programa também precisa rodar como administrador; o programa avisa quando percebe isso.

## Jeitos considerados
| Jeito | Prós | Contras |
|---|---|---|
| **Tauri com Rust (escolhido pelo dono)** | Visual moderno como o do MuMaster, leve, atualizador assinado pronto, .exe/instalador de verdade | Base nova para o dono manter |
| Python (tkinter + ctypes) | Mesma base dos outros programas dele | Visual simples; atualizador teria que ser feito à mão |
| AutoHotkey | Pronto mais rápido | Fraco para ler barras e para crescer |

## Como (decidido)
- Tauri 2 + Rust no núcleo; interface em HTML/TypeScript dentro do Tauri.
- Só o MU da frente.

## Minhas escolhas (o dono pode trocar)
- Núcleo em Rust com o crate `windows`: uma thread de entrada (SendInput), um gancho de mouse de baixo nível para X1/X2, RegisterHotKey para teclas, uma thread de leitura da tela (~20 leituras por segundo, só do retângulo das barras, via GDI BitBlt da área da janela da frente).
- Lógica sem Windows (cálculo de %, escolha de poção, tempos do combo) em módulo separado com testes (`cargo test` roda em qualquer sistema).
- Interface em TypeScript simples com Vite, sem framework pesado; abas Combo, Poções, Calibrar, Perfis, Configurações.
- Build do instalador (NSIS) e dos arquivos de atualização por GitHub Actions em máquina Windows; a chave de assinatura do atualizador fica nos segredos do repositório do dono.
- Teclas padrão das poções vazias até o dono escolher (cada servidor usa um jeito).

## Deixado para quem construir
- Visual e cores da interface.
- Detalhes do formato do JSON dos perfis.
- Valores padrão de esperas e limites.
