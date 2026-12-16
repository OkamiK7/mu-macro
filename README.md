# MU Macro

Macro para o MU Online no Windows: combo de habilidades, poções automáticas lendo as barras da tela, perfis por personagem, atalhos nos botões laterais do mouse e uma tecla que para tudo. Feito em Tauri 2 + Rust.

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

1. Baixe o `MU.Macro_x.y.z_x64-setup.exe` na página de Releases.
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

As configurações ficam em `%APPDATA%\MU Macro\config.json`. Se o arquivo estragar, o programa abre com o padrão e guarda o arquivo ruim como `config.json.quebrado`.

## Desenvolver

Precisa de Rust, Node 20 e, no Windows, do WebView2 (já vem no Windows 11).

```
npm install
cargo test --workspace
npm run tauri dev
```

A lógica (combo, poções, leitura das barras, parada, pausa) fica em `core/` e é testada em qualquer sistema. A parte do Windows fica em `src-tauri/src/win/`.

## Publicar uma versão

Uma vez só:
1. O repositório é https://github.com/OkamiK7/mu-macro. Deixe ele **público** em Settings > General > Danger Zone > Change visibility, porque a atualização automática baixa as versões de lá.
2. Gere a chave de assinatura das atualizações:
   ```
   npx tauri signer generate -w mu-macro.key
   ```
   Guarde o arquivo `mu-macro.key` e a senha num lugar seguro. Sem eles você não consegue mais publicar atualizações para quem já instalou.
3. No `src-tauri/tauri.conf.json`, troque `COLOQUE_A_CHAVE_PUBLICA` pelo conteúdo de `mu-macro.key.pub`.
4. No GitHub, em Settings > Secrets and variables > Actions, crie `TAURI_SIGNING_PRIVATE_KEY` (conteúdo de `mu-macro.key`) e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (a senha).

A cada versão:
1. Suba o número da versão em `src-tauri/tauri.conf.json`.
2. Crie e envie a tag:
   ```
   git tag v0.1.0
   git push origin v0.1.0
   ```
3. O GitHub Actions roda os testes, monta o instalador assinado e publica a release com o `latest.json`. Quem já tem o programa recebe a atualização ao abrir.

Para gerar o instalador no seu próprio PC, defina antes as variáveis `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` e rode `npm run tauri build`.
