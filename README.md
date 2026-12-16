# MU Macro

Macro para o MU Online no Windows: combo de habilidades, poções automáticas lendo as barras da tela, perfis por personagem, atalhos nos botões laterais do mouse e uma tecla que para tudo. Também vigia as janelas do MU e avisa no Telegram, com print, quando uma janela fecha, a tela trava ou o personagem morre. Feito em Tauri 2 + Rust.

**[Baixar a versão mais recente](https://github.com/OkamiK7/mu-macro-versoes/releases/latest)** (Windows 10 e 11, 64 bits). Baixe o arquivo `MU.Macro_x.y.z_x64-setup.exe`.

> **Aviso:** muitos servidores de MU proíbem macro. Leia as regras do seu servidor antes de usar. O uso é por sua conta e risco.

## Como é

Os prints usam dados de exemplo.

**Início:** o que está ligado e as barras lidas da tela.

![Aba Início](docs/prints/inicio.jpg)

**Combo:** a sequência de teclas, cliques e esperas.

![Aba Combo](docs/prints/combo.jpg)

**Poções:** quando tomar cada poção, e qual vem primeiro.

![Aba Poções](docs/prints/pocoes.jpg)

**Alertas:** a vigia das janelas e a ligação com o Telegram.

![Aba Alertas](docs/prints/alertas.jpg)

## O que ele faz e o que ele não faz

Faz:
- Aperta teclas e clica como se fosse o seu teclado e o seu mouse.
- Olha os pixels das barras de HP, SD e Mana na tela.
- Só age quando o MU está na frente. Se você trocar de janela, ele pausa na hora.

Não faz:
- Não lê nem muda a memória do jogo.
- Não injeta nada no jogo e não mexe nos arquivos dele.
- Não toca na comunicação do jogo com o servidor.

Mesmo assim, muitos servidores proíbem macro. Leia as regras do seu servidor antes de usar.

## Instalar

1. Baixe o `MU.Macro_x.y.z_x64-setup.exe` na [página de versões](https://github.com/OkamiK7/mu-macro-versoes/releases/latest).
2. Instale. Ele instala só para o seu usuário, sem pedir administrador.
3. Abra o MU Macro. Ao abrir, ele procura versão nova sozinho.

Se o MU roda como administrador, o MU Macro também precisa rodar como administrador. Senão o Windows bloqueia as teclas. A aba Início avisa quando isso acontece.

## Primeiros passos

### 1. Calibrar as barras
1. Deixe o MU na frente por um instante e volte para o MU Macro.
2. Na aba **Calibrar**, clique em **Tirar print do MU**.
3. Para HP, SD e Mana, clique no topo e depois no fundo de cada barra. Use **Pular barra** se não quiser uma.
4. Clique em **Salvar calibração**.

A calibração vale para aquela resolução. Se mudar a resolução do jogo, calibre de novo.

### 2. Combo
Na aba **Combo**, monte a sequência com **+ Tecla**, **+ Clique** e **+ Espera**. Escolha o atalho (padrão `X2`, o botão lateral da frente) e o modo:
- **Enquanto segura o botão:** roda enquanto você segura.
- **Liga e desliga a cada aperto:** um aperto liga, outro desliga.

### 3. Poções
Na aba **Poções**, ligue cada barra, diga abaixo de quantos % ela toma a poção, a tecla e a espera mínima entre uma e outra. A de cima tem prioridade. O atalho padrão para ligar e desligar as poções é `X1`. Se o HP cair de uma vez (padrão 25%), a poção de HP vem primeiro.

Se a barra não puder ser lida (calibração de outra resolução, menu na frente, janela minimizada), nenhuma poção é tomada.

### 4. Atalhos
Teclas aceitas: letras, números, `F1` a `F24`, `Num0` a `Num9`, `Space`, `Tab`, `Enter`, `Esc`, `Insert`, `Delete`, `Home`, `End`, `PageUp`, `PageDown` e combinações como `Ctrl+F7`. Os botões laterais do mouse são `X1` e `X2`.

- **Parada geral:** `F12` por padrão. Para combo e poções na hora.
- **Próximo perfil:** opcional, na aba Perfis.
- O programa não deixa salvar dois atalhos iguais.

### 5. Perfis
Na aba **Perfis**, crie um perfil por personagem. Cada um tem o seu combo e as suas poções.

### 6. Alertas no Telegram
Na aba **Alertas**, ligue **Vigiar as janelas do MU** e aperte **Ligar meu Telegram**. O Telegram abre no bot; aperte **Começar** (Start). Depois use **Mandar teste** para conferir.

Você recebe uma mensagem quando:
- uma janela do MU fecha;
- a imagem de um MU fica parada pelo tempo escolhido (padrão 3 minutos);
- este PC para de dar sinal (MU Macro fechado, PC desligado ou sem internet), e outra quando ele volta;
- o personagem morre. O programa vê o cristal de HP vazio e lê a frase "X KILLED Y" na tela para dizer se foi um player ("foi morto pelo player Fulano em Lorencia") ou os mobs do spot. Mortes para boss ou mob de evento não geram aviso; ficam só no relatório.

Cada aviso chega com o print da janela. Os prints ficam em `Documentos\MU Macro\prints`, e as mortes também vão para `relatorio_mortes.csv`, na mesma pasta.

A vigia olha todas as janelas do MU, mesmo atrás de outras, mas não consegue ler uma janela minimizada. Ela só olha; quem aperta teclas continua sendo o combo, no MU da frente. Os MUs aparecem numerados ("MU 1", "MU 2") na ordem em que foram abertos.

No Telegram, o bot aceita `/status` (seus PCs), `/print` (print de todas as janelas do MU), `/ligar CÓDIGO` (liga este PC pelo celular, com o código da aba Alertas), `/desligar` (para de avisar neste chat) e `/apagar` (apaga tudo o que está guardado sobre você).

O servidor guarda só o número do seu chat no Telegram, o nome do PC, o horário do último sinal e quantas janelas estão abertas.

As configurações ficam em `%APPDATA%\MU Macro\config.json`, e o cadastro do PC no servidor de alertas em `credenciais.json`, na mesma pasta. Se o `config.json` estragar, o programa abre com o padrão e guarda o arquivo ruim como `config.json.quebrado`.

## Desenvolver

Precisa de Rust, Node 24 e, no Windows, do WebView2 (já vem no Windows 11).

```
npm install
cargo test --workspace
npm run tauri dev
```

A lógica (combo, poções, leitura das barras, parada, pausa) fica em `core/` e é testada em qualquer sistema. A parte do Windows fica em `src-tauri/src/win/`.

## Publicar uma versão

Uma vez só:
1. As versões são copiadas para o repositório público https://github.com/OkamiK7/mu-macro-versoes, de onde a atualização automática baixa. Crie uma chave do GitHub (fine-grained token) com acesso só a esse repositório e permissão **Contents: Read and write**, e guarde-a no segredo `VERSOES_TOKEN`.
2. Gere a chave de assinatura das atualizações:
   ```
   npx tauri signer generate -w mu-macro.key
   ```
   Guarde o arquivo `mu-macro.key` e a senha num lugar seguro. Sem eles você não consegue mais publicar atualizações para quem já instalou.
3. No `src-tauri/tauri.conf.json`, troque `COLOQUE_A_CHAVE_PUBLICA` pelo conteúdo de `mu-macro.key.pub`.
4. No GitHub, em Settings > Secrets and variables > Actions, crie `TAURI_SIGNING_PRIVATE_KEY` (conteúdo de `mu-macro.key`) e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (a senha).

5. Para os alertas, publique o servidor seguindo `servidor/README.md` e crie a variável `MU_MACRO_SERVIDOR` (em Settings > Secrets and variables > Actions > Variables) com o endereço dele, por exemplo `https://mu-macro-alertas.seu-nome.workers.dev`. Sem ela, a aba Alertas avisa que o servidor não foi configurado.

A cada versão:
1. Suba o número da versão em `src-tauri/tauri.conf.json`.
2. Crie e envie a tag:
   ```
   git tag v0.1.0
   git push origin v0.1.0
   ```
3. O GitHub Actions roda os testes, monta o instalador assinado e publica a release com o `latest.json`. Quem já tem o programa recebe a atualização ao abrir.

Para gerar o instalador no seu próprio PC, defina antes as variáveis `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` e `MU_MACRO_SERVIDOR` e rode `npm run tauri build`.
