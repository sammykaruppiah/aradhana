-- The payment service's records (Cloudflare D1, which is SQLite).
-- Apply once per database: wrangler d1 execute <name> --file schema.sql
-- Nothing here holds card, bank, UPI or phone details: providers keep those.

CREATE TABLE IF NOT EXISTS payments (
  provider TEXT NOT NULL,
  payment_id TEXT NOT NULL,
  mode TEXT NOT NULL CHECK (mode IN ('test', 'live')),
  tier TEXT NOT NULL CHECK (tier IN ('standard', 'supporter', 'sponsor')),
  amount INTEGER NOT NULL CHECK (amount > 0),          -- paise
  currency TEXT NOT NULL,
  fee INTEGER,                                         -- paise, when the provider says
  places INTEGER NOT NULL DEFAULT 0,                   -- churches sponsored
  status TEXT NOT NULL CHECK (status IN ('captured', 'failed', 'refunded', 'partially_refunded')),
  refunded_amount INTEGER NOT NULL DEFAULT 0,
  email TEXT,                                          -- only with STORE_EMAIL=true
  acknowledgement TEXT,                                -- only with the payer's consent
  occurred_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (provider, payment_id)
);

CREATE TABLE IF NOT EXISTS refunds (
  provider TEXT NOT NULL,
  refund_id TEXT NOT NULL,
  payment_id TEXT NOT NULL,
  amount INTEGER NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('pending', 'processed')),
  occurred_at TEXT NOT NULL,
  PRIMARY KEY (provider, refund_id)
);
CREATE INDEX IF NOT EXISTS refunds_by_payment ON refunds (provider, payment_id);

-- Webhook deliveries already processed (idempotency and an audit trail).
CREATE TABLE IF NOT EXISTS events (
  provider TEXT NOT NULL,
  event_id TEXT NOT NULL,
  received_at TEXT NOT NULL,
  PRIMARY KEY (provider, event_id)
);

-- Requests for sponsored access. Every field but the date is optional.
CREATE TABLE IF NOT EXISTS requests (
  id TEXT PRIMARY KEY,
  churches INTEGER NOT NULL DEFAULT 1,
  region TEXT,
  message TEXT,
  email TEXT,
  status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'fulfilled', 'declined')),
  places INTEGER NOT NULL DEFAULT 0,
  ip_hash TEXT,                                        -- salted, for rate limiting only
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS requests_by_ip ON requests (ip_hash, created_at);

-- Corrections to the count of sponsored places (with a reason).
CREATE TABLE IF NOT EXISTS adjustments (
  id TEXT PRIMARY KEY,
  places INTEGER NOT NULL,
  reason TEXT NOT NULL,
  created_at TEXT NOT NULL
);

-- Questions, suggestions and problems sent from the website's Feedback
-- button. Only the message is required; the name and email are optional
-- (email only for a reply). Never shown publicly.
CREATE TABLE IF NOT EXISTS feedback (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('question', 'suggestion', 'problem')),
  message TEXT NOT NULL,
  name TEXT,
  email TEXT,
  page TEXT,                                           -- which page it was sent from
  status TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'read', 'answered', 'closed')),
  note TEXT,                                           -- the owner's own note
  ip_hash TEXT,                                        -- salted, for rate limiting only
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS feedback_by_ip ON feedback (ip_hash, created_at);
CREATE INDEX IF NOT EXISTS feedback_by_date ON feedback (created_at);
