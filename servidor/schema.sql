-- Banco D1 do servidor de alertas do MU Macro.
CREATE TABLE IF NOT EXISTS pcs (
  id TEXT PRIMARY KEY,
  chave_hash TEXT NOT NULL,
  nome TEXT NOT NULL,
  chat_id INTEGER,
  criado INTEGER NOT NULL,
  ultimo_sinal INTEGER,
  vigia_ligada INTEGER NOT NULL DEFAULT 0,
  janelas INTEGER NOT NULL DEFAULT 0,
  avisado_offline INTEGER NOT NULL DEFAULT 0,
  hora_inicio INTEGER NOT NULL DEFAULT 0,
  hora_contagem INTEGER NOT NULL DEFAULT 0,
  descartados INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS pcs_chat ON pcs (chat_id);
CREATE INDEX IF NOT EXISTS pcs_sinal ON pcs (vigia_ligada, avisado_offline, ultimo_sinal);

-- /print do Telegram: o PC busca e apaga o pedido em GET /pcs/eu.
CREATE TABLE IF NOT EXISTS pedidos_print (
  pc_id TEXT PRIMARY KEY,
  pedido INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS codigos (
  codigo TEXT PRIMARY KEY,
  pc_id TEXT NOT NULL,
  expira INTEGER NOT NULL
);

-- Bosses e mobs de evento do servidor (dados/mu_last_pvp.sql). A morte para um deles não vira
-- alerta no Telegram.
CREATE TABLE IF NOT EXISTS mobs_evento (
  nome TEXT PRIMARY KEY,
  tipo TEXT NOT NULL,
  mapas TEXT NOT NULL
);

-- Agenda das invasões, horário de Brasília.
CREATE TABLE IF NOT EXISTS invasoes (
  horario TEXT NOT NULL,
  evento TEXT NOT NULL,
  PRIMARY KEY (horario, evento)
);
