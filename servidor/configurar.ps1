# Configura e publica o servidor de alertas do MU Macro na Cloudflare.
# Rode dentro da pasta "servidor":  powershell -ExecutionPolicy Bypass -File .\configurar.ps1
# Pode rodar de novo quantas vezes quiser: ele reaproveita o que já existe.

# O wrangler escreve avisos no canal de erro; os passos conferem o codigo de saida.
$ErrorActionPreference = 'Continue'
Set-Location -Path $PSScriptRoot

function Passo($texto) { Write-Host ""; Write-Host "==> $texto" -ForegroundColor Cyan }
function Parar($texto) { Write-Host ""; Write-Host $texto -ForegroundColor Red; exit 1 }

# 1. Node 20 ou mais novo
Passo "Conferindo o Node"
$versaoNode = $null
try { $versaoNode = (& node -v) 2>$null } catch { }
if (-not $versaoNode -or [int]($versaoNode.TrimStart('v').Split('.')[0]) -lt 20) {
    Parar "Precisa do Node 20 ou mais novo. Instale a versao LTS em https://nodejs.org, feche e abra o terminal, e rode de novo."
}
Write-Host "Node $versaoNode ok."

# 2. Token do bot (digitado por voce, sem aparecer na tela)
Passo "Token do bot do Telegram"
Write-Host "Cole o token que o @BotFather mostrou e aperte Enter (ele nao aparece na tela)."
$seguro = Read-Host -AsSecureString "Token"
$token = [Runtime.InteropServices.Marshal]::PtrToStringAuto([Runtime.InteropServices.Marshal]::SecureStringToBSTR($seguro))
$token = $token.Trim()
if (-not $token) { Parar "Nenhum token colado." }
try {
    $eu = Invoke-RestMethod -Uri "https://api.telegram.org/bot$token/getMe" -Method Get -ErrorAction Stop
} catch {
    Parar "O Telegram recusou esse token. Confira no @BotFather (comando /token) e rode de novo."
}
$botNome = $eu.result.username
Write-Host "Bot encontrado: @$botNome"

# 3. Pacotes
Passo "Instalando os pacotes do servidor"
if (-not (Test-Path node_modules)) { & npm install; if ($LASTEXITCODE -ne 0) { Parar "O npm install falhou." } }
else { Write-Host "Ja instalados." }

# 4. Entrar na Cloudflare
Passo "Entrando na Cloudflare"
$quem = (& npx wrangler whoami 2>&1 | Out-String)
if ($quem -match 'not authenticated|You are not logged in') {
    Write-Host "Vai abrir o navegador. Entre na sua conta da Cloudflare e clique em Allow."
    & npx wrangler login
    if ($LASTEXITCODE -ne 0) { Parar "Nao deu para entrar na Cloudflare." }
} else { Write-Host "Ja conectado." }

# 5. Banco D1
Passo "Banco de dados"
function IdDoBanco {
    $lista = (& npx wrangler d1 list --json 2>$null | Out-String)
    $inicio = $lista.IndexOf('[')
    if ($inicio -lt 0) { return $null }
    $bancos = $lista.Substring($inicio) | ConvertFrom-Json
    $b = $bancos | Where-Object { $_.name -eq 'mu-macro' } | Select-Object -First 1
    if ($b) { return $b.uuid } else { return $null }
}
$idBanco = IdDoBanco
if (-not $idBanco) {
    & npx wrangler d1 create mu-macro --no-update-config
    if ($LASTEXITCODE -ne 0) { Parar "Nao deu para criar o banco." }
    $idBanco = IdDoBanco
}
if (-not $idBanco) { Parar "Criei o banco, mas nao achei o id dele. Rode de novo." }
Write-Host "Banco mu-macro: $idBanco"

# 6. wrangler.toml com o id do banco e o nome do bot
$toml = Get-Content wrangler.toml -Raw
$toml = [regex]::Replace($toml, 'database_id = "[^"]*"', "database_id = `"$idBanco`"")
$toml = [regex]::Replace($toml, 'BOT_NOME = "[^"]*"', "BOT_NOME = `"$botNome`"")
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'wrangler.toml'), $toml, (New-Object Text.UTF8Encoding $false))

# 7. Tabelas
Passo "Criando as tabelas"
& npx wrangler d1 execute mu-macro --remote --file schema.sql --yes
if ($LASTEXITCODE -ne 0) { Parar "Nao deu para criar as tabelas." }

# 8. Publicar com os segredos
Passo "Publicando o servidor"
$bytes = New-Object byte[] 24
[Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
$segredo = -join ($bytes | ForEach-Object { $_.ToString('x2') })
$arquivoSegredos = Join-Path $env:TEMP ("mu-macro-" + [guid]::NewGuid().ToString() + ".json")
try {
    @{ TELEGRAM_TOKEN = $token; SEGREDO_WEBHOOK = $segredo } | ConvertTo-Json | Set-Content -Path $arquivoSegredos -Encoding ASCII
    $saida = (& npx wrangler deploy --secrets-file $arquivoSegredos 2>&1 | Out-String)
    Write-Host $saida
    if ($LASTEXITCODE -ne 0) {
        if ($saida -match 'subdomain') {
            Parar "Falta escolher o seu endereco workers.dev. Abra dash.cloudflare.com, entre em Workers & Pages uma vez, escolha o nome e rode este script de novo."
        }
        Parar "A publicacao falhou. Veja a mensagem acima."
    }
} finally {
    Remove-Item -Path $arquivoSegredos -Force -ErrorAction SilentlyContinue
}
$endereco = [regex]::Match($saida, 'https://[A-Za-z0-9.-]+\.workers\.dev').Value
if (-not $endereco) { Parar "Publicou, mas nao achei o endereco na saida. Rode de novo." }

# 9. Ligar o bot ao servidor
Passo "Ligando o bot ao servidor"
try {
    $resposta = Invoke-RestMethod -Uri "https://api.telegram.org/bot$token/setWebhook" -Method Post -Body @{ url = "$endereco/telegram"; secret_token = $segredo } -ErrorAction Stop
} catch { $resposta = $null }
if (-not $resposta -or -not $resposta.ok) { Parar "O Telegram nao aceitou o endereco do servidor." }

Write-Host ""
Write-Host "Pronto! Servidor no ar em $endereco" -ForegroundColor Green
Write-Host "Ultimo passo: no GitHub do MU Macro, crie a variavel MU_MACRO_SERVIDOR com esse endereco."
Write-Host "(Settings > Secrets and variables > Actions > aba Variables > New repository variable)"
