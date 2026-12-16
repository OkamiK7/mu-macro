# MU Macro: alertas de desconexão (desenho)

Data: 2026-12-16. Pedido: algo parecido com o AFK Utils dentro do MU Macro, com servidor no meio para outras pessoas usarem.

## O que o AFK Utils faz (análise por fora, v1.2.26)
- Electron, instalador sem assinatura, sobe como administrador, atualiza pelo GitHub.
- Exige conta (login na API dele) e registra o PC com processador, memória, placa de vídeo, Windows e um ID da máquina; manda sinal a cada 60 s.
- Procura janelas de título "mu", "main" ou "mu online" a cada 2 s; janela some por 45 s e o Windows confirma que ela não existe mais → "Servidor desconectar".
- Telegram e e-mail saem do servidor dele. "Máquina offline" é o servidor percebendo que o sinal parou.
- Extras: MU Helper parou ou chegou a um nível (lê a cor do botão do Helper), e liberar memória RAM.
- Nada de leitura de memória do jogo, injeção ou teclas simuladas.
Nada do código dele é copiado; só o comportamento visto de fora serve de referência.

## Decisões do usuário
- Na desconexão a janela fecha ou fica aberta com aviso: perceber as duas.
- Aviso na tela: detectar "tela parada" (imagem do MU sem mudar por alguns minutos).
- Canais: Telegram e e-mail; começar só com Telegram, e-mail quando houver domínio.
- Servidor no meio, em Cloudflare Workers, para outros usuários usarem.
- Cada usuário entra pelo Telegram (sem senha).

## Escopo da versão 1
Alertas no Telegram para:
1. **Janela do MU fechou.**
2. **Tela do MU parada** por N minutos (padrão 3, ajustável de 1 a 30).
3. **PC parou de dar sinal** (MU Macro fechado, PC desligado ou sem internet) e aviso quando volta.

Fica para depois: e-mail, MU Helper parou ou chegou a um nível, liberar memória, painel na web, planos pagos.

O que não muda: combo e poções continuam só no MU da frente. A vigia só olha as janelas e avisa; nunca aperta teclas nelas. Continua sem ler memória do jogo, sem injeção, sem mexer em arquivos ou na rede do jogo.

## Como fica

### Programa (MU Macro)
- **Vigia** (núcleo, lógica pura e testada): recebe a cada 5 s a lista de janelas do MU com um "retrato" pequeno de cada uma e devolve eventos.
  - Janela some da lista e o Windows confirma que ela não existe → espera 10 s → `JanelaFechada`.
  - Retrato: imagem reduzida para 32x18 em tons de cinza. Mudou pouco (diferença média abaixo de um limite) durante N minutos → `TelaParada`, uma vez só; volta a valer quando a imagem muda.
  - Janela minimizada não é lida e não conta como parada; aparece como "minimizada" na tela.
  - Janelas com o mesmo título viram "MU 1", "MU 2"... pela ordem em que apareceram.
- **Windows**: lista as janelas com o mesmo filtro do MU Macro (exe ou título) e tira o retrato de cada uma mesmo por trás de outras (PrintWindow com conteúdo completo).
- **Ligação com o servidor**: na primeira vez o PC pede um ID e uma chave ao servidor e guarda num arquivo à parte da configuração. Manda sinal a cada 2 minutos e os eventos assim que acontecem, tentando de novo se a internet cair.
- **Aba "Alertas"** nova: ligar e desligar a vigia, minutos de tela parada, nome do PC, botão "Ligar meu Telegram" (abre o bot com um código), estado da ligação, botão "Mandar teste", lista das janelas vigiadas com o estado de cada uma.

### Servidor (Cloudflare Workers + banco D1)
- Pasta nova `servidor/` no mesmo repositório, em TypeScript.
- Rotas:
  - `POST /pcs` → cria o PC (nome) e devolve ID e chave. A chave vai em todo pedido seguinte.
  - `POST /pcs/codigo` → código de 10 minutos para ligar o Telegram; o programa abre `t.me/<bot>?start=<código>`.
  - `GET /pcs/eu` → se o Telegram está ligado e o nome do PC.
  - `POST /sinal` → "estou vivo", com o número de janelas vigiadas e se a vigia está ligada.
  - `POST /eventos` → `janela_fechada`, `tela_parada` ou `teste`, com o nome da janela; o servidor manda a mensagem no Telegram.
  - `POST /telegram` → recebe o bot (protegido pelo segredo do webhook do Telegram).
- Bot: `/start <código>` liga o chat ao PC; `/status` lista os PCs e o último sinal; `/desligar` tira o PC; `/apagar` apaga tudo daquela pessoa.
- Tarefa a cada 5 minutos: PC com vigia ligada e sem sinal há mais de 6 minutos → "PC parou de dar sinal", uma vez; quando volta → "PC voltou".
- Limites contra abuso: no máximo 30 mensagens por hora por PC; o resto é descartado e contado.
- Guarda só: ID do chat do Telegram, nome do PC, último sinal, número de janelas. Nada de hardware.
- Conta grátis da Cloudflare: 100 mil pedidos por dia. Com sinal a cada 2 minutos cabem uns 60 PCs ligados o dia todo com folga para eventos; acima disso é preciso o plano pago ou sinal mais espaçado.

### O que fica com o usuário
- Criar a conta na Cloudflare e o bot no @BotFather.
- Rodar os comandos de publicação do servidor que o README vai listar (criar o banco, colocar o token do bot como segredo, publicar, apontar o webhook).
- Colocar o endereço do servidor e o nome do bot no MU Macro antes de gerar a versão.

## Testes
- Núcleo: vigia com janelas que somem, voltam, ficam paradas, mudam, minimizam; contagem do tempo; um evento só por queda.
- Servidor: rotas com banco de teste (código expira, código usado uma vez, chave errada recusada, limite por hora, tarefa de PC sem sinal, /apagar).
- Programa: comandos novos e a fila de envio com servidor fora do ar.
