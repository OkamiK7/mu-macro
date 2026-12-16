# Servidor de alertas do MU Macro

Recebe os avisos do MU Macro e manda no Telegram. Roda na Cloudflare (Workers + banco D1), no plano grátis.

O que ele guarda de cada PC: o número do chat no Telegram, o nome do PC, o horário do último sinal, quantas janelas do MU estavam abertas e uma chave guardada só como hash. Nada do hardware.

## Jeito fácil (Windows)

Com a conta da Cloudflare criada e o bot feito no @BotFather, rode dentro desta pasta:

```
powershell -ExecutionPolicy Bypass -File .\configurar.ps1
```

Ele pede só o token do bot (sem mostrar na tela), abre o navegador para você entrar na Cloudflare e faz os passos 3 a 9 abaixo sozinho. No fim mostra o endereço do servidor para o passo 10. Pode rodar de novo sem problema.

## Publicar pela primeira vez (passo a passo)

Precisa de Node 20. Todos os comandos rodam dentro desta pasta (`servidor`).

1. Crie uma conta grátis na Cloudflare.
2. No Telegram, fale com o **@BotFather**, mande `/newbot` e siga os passos. Guarde o **token** que ele mostra e o **nome do bot** (o que termina em `bot`, sem o `@`).
3. Instale e entre na Cloudflare:
   ```
   npm install
   npx wrangler login
   ```
4. Crie o banco e copie o `database_id` que aparecer para o `wrangler.toml`, no lugar de `COLOQUE_O_ID_DO_BANCO`:
   ```
   npx wrangler d1 create mu-macro
   ```
5. Crie as tabelas:
   ```
   npx wrangler d1 execute mu-macro --remote --file schema.sql
   ```
6. No `wrangler.toml`, troque `COLOQUE_O_NOME_DO_BOT` pelo nome do bot.
7. Guarde o token do bot e um segredo do webhook (gere um com o segundo comando abaixo):
   ```
   npx wrangler secret put TELEGRAM_TOKEN
   node -e "console.log(require('crypto').randomBytes(24).toString('hex'))"
   npx wrangler secret put SEGREDO_WEBHOOK
   ```
8. Publique. O endereço do servidor aparece no fim, algo como `https://mu-macro-alertas.seu-nome.workers.dev`:
   ```
   npx wrangler deploy
   ```
9. Diga ao Telegram para mandar as mensagens do bot para o servidor. Troque `TOKEN`, `ENDERECO` e `SEGREDO` pelos seus valores e abra o endereço no navegador; a resposta deve ter `"ok":true`:
   ```
   https://api.telegram.org/botTOKEN/setWebhook?url=ENDERECO/telegram&secret_token=SEGREDO
   ```
10. No GitHub do MU Macro, crie a variável `MU_MACRO_SERVIDOR` com o endereço do passo 8. A próxima versão publicada já sai ligada ao servidor.

## Atualizar

Depois de mudar o código: `npm test` e `npx wrangler deploy`. Se o `schema.sql` mudar, rode o passo 5 de novo.

## Limites

O plano grátis aceita 100 mil pedidos por dia. Cada PC com a vigia ligada faz cerca de 1.440 pedidos por dia (sinal e conferência a cada 2 minutos), então cabem uns 60 PCs ligados o dia todo, com folga para os avisos. Acima disso, é preciso o plano pago da Cloudflare. Cada PC pode mandar até 30 avisos por hora; o que passar disso é descartado.

## Testar

```
npm test
npm run tipos
```
