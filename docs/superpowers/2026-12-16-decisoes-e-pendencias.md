# MU Macro v1: decisões tomadas e pendências

## Decisões tomadas durante a construção
- Ruling: repositório de trabalho em /home/user/mu-macro, cópia sincronizada para /mnt/project-files/mu-macro (sem target/node_modules) — pasta compartilhada é lenta para build — custo: nenhum se a sincronização final rodar.
- Task 4: Ruling: queda brusca compara com o maior HP dos últimos 300 ms, não só com a leitura anterior — leituras a cada 50 ms nunca mostrariam 25 pontos de uma vez — custo se errado: HP passa na frente com mais frequência.
- Task 8: Ruling: print_do_mu devolve o último quadro capturado enquanto o MU estava na frente (guardado pelo motor a cada 50 ms), não um print novo — ao clicar no botão a janela da frente é o MU Macro, e o BitBlt da tela pegaria o próprio programa — custo se errado: print pode estar alguns segundos velho; a tela pede para passar no MU antes.
- Task 8: Ruling: niveis_de também devolve tudo None se a calibração não bate com o tamanho do quadro (defesa extra além de calibracao_para) — custo: nenhum.
- Task 8: Ruling: troca de perfil pelo atalho salva o config na hora (best effort) — para o perfil ativo sobreviver a fechar o programa — custo: uma escrita de arquivo por troca.
- Task 9: Ruling: package.json fica na raiz do repositório (vite com raiz "ui", saída ui/dist) em vez de ui/package.json — o Tauri roda beforeBuildCommand na raiz do app e o tauri-action acha o CLI pelo package.json da raiz — custo se errado: só mover o arquivo.
- Task 9: Ruling: criado ui/src/ui.ts com ajudantes de DOM e o salvar com mensagem, fora da lista de arquivos do plano — evita repetir o mesmo código em seis abas — custo: nenhum.
- Task 9: Ruling: atalho de próximo perfil e parada geral editados na UI valem para todos os perfis (gravados em cada perfil) — são atalhos do programa, não do personagem — custo: quem quiser por perfil não consegue pela UI.
- Task 10: Ruling: a checagem de atualização fica em ui/src/atualizar.ts (arquivo novo) chamado do main.ts — separa do resto — custo: nenhum.
- Task 10: Ruling: workflow roda npm ci na raiz (package.json da raiz, Ruling da Task 9) e o instalador usa installMode passive no updater — custo: nenhum.
- Final: Ruling: I6 arquivo travado (antivírus) — tenta 5 vezes em 1 s e então abre com padrão; não dá para copiar o que não se consegue ler — custo: se continuar travado, um salvar depois pode sobrescrever.
- Final: Ruling: I7 DPI do retângulo cliente — corrigido mapeando os dois cantos com ClientToScreen; sem teste porque é só Windows (só cargo check) — custo: precisa conferir num PC com 125%.
- Final: Ruling: detecção de painel usa cor (não-viva e máx ≥70 = estranha) e líquido suspenso sobre ≥3 vazias, tolerância 2 — custo: tooltip escuro cobrindo a bola inteira ainda lê como vazio.

## Pequenas melhorias deixadas para depois (revisão final)
- rechecar a janela da frente antes de cada tecla
- Ctrl/Shift/Alt sozinhos como atalho nunca disparam (gancho dá VK esquerdo/direito)
- teclas Num sem NumLock e Pause com scancode errado
- gravar_config salva fora da trava da config
- segurar_tecla_ms sem limite e parar_tudo vazio vindo do JSON
- UI mantém edição recusada depois de erro ao salvar
- falha dos ganchos ou pânico da thread não aparece na tela
- print_do_mu roda na thread principal
- resolução do timer do Windows (~15,6 ms)
- README não diz que o MU precisa estar em janela ou sem borda
- workflow publica com SEU_USUARIO/chave ainda no lugar
- Início não mostra pausado; queda brusca não pode ser 0 pela UI

## Precisa conferir no Windows
- Leitura das barras com o Windows em 125% e 150%, MU em janela.
- Se o MU aceita as teclas simuladas por scancode.
