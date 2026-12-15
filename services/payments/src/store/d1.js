/**
 * The store in Cloudflare D1 (free tier is ample: a few rows a day). Tables
 * are in `schema.sql`. Every statement is bound, never built from text.
 */
export class D1Store {
  constructor(db) {
    this.db = db;
  }

  async claimEvent(provider, eventId) {
    const result = await this.db
      .prepare("INSERT OR IGNORE INTO events (provider, event_id, received_at) VALUES (?, ?, ?)")
      .bind(provider, eventId, new Date().toISOString())
      .run();
    return (result.meta?.changes ?? 0) > 0;
  }

  async getPayment(provider, paymentId) {
    const row = await this.db
      .prepare("SELECT * FROM payments WHERE provider = ? AND payment_id = ?")
      .bind(provider, paymentId)
      .first();
    return row ? paymentFromRow(row) : null;
  }

  async putPayment(p) {
    await this.db
      .prepare(
        `INSERT INTO payments (provider, payment_id, mode, tier, amount, currency, fee, places,
           status, refunded_amount, email, acknowledgement, occurred_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (provider, payment_id) DO UPDATE SET
           tier = excluded.tier, fee = excluded.fee, places = excluded.places,
           status = excluded.status, refunded_amount = excluded.refunded_amount,
           email = excluded.email, acknowledgement = excluded.acknowledgement,
           updated_at = excluded.updated_at`,
      )
      .bind(
        p.provider,
        p.paymentId,
        p.mode,
        p.tier,
        p.amount,
        p.currency,
        p.fee,
        p.places,
        p.status,
        p.refundedAmount,
        p.email,
        p.acknowledgement,
        p.occurredAt,
        p.updatedAt,
      )
      .run();
  }

  async putRefund(r) {
    await this.db
      .prepare(
        `INSERT INTO refunds (provider, refund_id, payment_id, amount, status, occurred_at)
         VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT (provider, refund_id) DO UPDATE SET
           status = CASE WHEN refunds.status = 'processed' THEN 'processed' ELSE excluded.status END`,
      )
      .bind(r.provider, r.refundId, r.paymentId, r.amount, r.status, r.occurredAt)
      .run();
  }

  async refundsFor(provider, paymentId) {
    const { results } = await this.db
      .prepare("SELECT * FROM refunds WHERE provider = ? AND payment_id = ?")
      .bind(provider, paymentId)
      .all();
    return results.map((row) => ({
      provider: row.provider,
      refundId: row.refund_id,
      paymentId: row.payment_id,
      amount: row.amount,
      status: row.status,
      occurredAt: row.occurred_at,
    }));
  }

  async listPayments() {
    const { results } = await this.db.prepare("SELECT * FROM payments ORDER BY occurred_at").all();
    return results.map(paymentFromRow);
  }

  async addRequest(q) {
    await this.db
      .prepare(
        `INSERT INTO requests (id, churches, region, message, email, status, places, ip_hash,
           created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
      )
      .bind(
        q.id,
        q.churches,
        q.region,
        q.message,
        q.email,
        q.status,
        q.places,
        q.ipHash,
        q.createdAt,
        q.updatedAt,
      )
      .run();
  }

  async getRequest(id) {
    const row = await this.db.prepare("SELECT * FROM requests WHERE id = ?").bind(id).first();
    return row ? requestFromRow(row) : null;
  }

  async updateRequest(id, changes) {
    const result = await this.db
      .prepare("UPDATE requests SET status = ?, places = ?, updated_at = ? WHERE id = ?")
      .bind(changes.status, changes.places, changes.updatedAt, id)
      .run();
    return (result.meta?.changes ?? 0) > 0;
  }

  async listRequests() {
    const { results } = await this.db.prepare("SELECT * FROM requests ORDER BY created_at").all();
    return results.map(requestFromRow);
  }

  async countRequestsSince(ipHash, sinceIso) {
    const row = await this.db
      .prepare("SELECT COUNT(*) AS n FROM requests WHERE ip_hash = ? AND created_at >= ?")
      .bind(ipHash, sinceIso)
      .first();
    return row?.n ?? 0;
  }

  async addAdjustment(a) {
    await this.db
      .prepare("INSERT INTO adjustments (id, places, reason, created_at) VALUES (?, ?, ?, ?)")
      .bind(a.id, a.places, a.reason, a.createdAt)
      .run();
  }

  async listAdjustments() {
    const { results } = await this.db
      .prepare("SELECT * FROM adjustments ORDER BY created_at")
      .all();
    return results.map((row) => ({
      id: row.id,
      places: row.places,
      reason: row.reason,
      createdAt: row.created_at,
    }));
  }

  async addFeedback(f) {
    await this.db
      .prepare(
        `INSERT INTO feedback (id, kind, message, name, email, page, status, note, ip_hash,
           created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
      )
      .bind(
        f.id,
        f.kind,
        f.message,
        f.name,
        f.email,
        f.page,
        f.status,
        f.note,
        f.ipHash,
        f.createdAt,
        f.updatedAt,
      )
      .run();
  }

  /** Newest first; only one status when `status` is given. */
  async listFeedback(status = null) {
    const query = status
      ? this.db
          .prepare("SELECT * FROM feedback WHERE status = ? ORDER BY created_at DESC")
          .bind(status)
      : this.db.prepare("SELECT * FROM feedback ORDER BY created_at DESC");
    const { results } = await query.all();
    return results.map(feedbackFromRow);
  }

  async updateFeedback(id, changes) {
    const result = await this.db
      .prepare("UPDATE feedback SET status = ?, note = ?, updated_at = ? WHERE id = ?")
      .bind(changes.status, changes.note, changes.updatedAt, id)
      .run();
    return (result.meta?.changes ?? 0) > 0;
  }

  async countFeedbackSince(ipHash, sinceIso) {
    const row = await this.db
      .prepare("SELECT COUNT(*) AS n FROM feedback WHERE ip_hash = ? AND created_at >= ?")
      .bind(ipHash, sinceIso)
      .first();
    return row?.n ?? 0;
  }
}

function paymentFromRow(row) {
  return {
    provider: row.provider,
    paymentId: row.payment_id,
    mode: row.mode,
    tier: row.tier,
    amount: row.amount,
    currency: row.currency,
    fee: row.fee,
    places: row.places,
    status: row.status,
    refundedAmount: row.refunded_amount,
    email: row.email,
    acknowledgement: row.acknowledgement,
    occurredAt: row.occurred_at,
    updatedAt: row.updated_at,
  };
}

function requestFromRow(row) {
  return {
    id: row.id,
    churches: row.churches,
    region: row.region,
    message: row.message,
    email: row.email,
    status: row.status,
    places: row.places,
    ipHash: row.ip_hash,
    createdAt: row.created_at,
    updatedAt: row.updated_at,
  };
}

function feedbackFromRow(row) {
  return {
    id: row.id,
    kind: row.kind,
    message: row.message,
    name: row.name,
    email: row.email,
    page: row.page,
    status: row.status,
    note: row.note,
    ipHash: row.ip_hash,
    createdAt: row.created_at,
    updatedAt: row.updated_at,
  };
}
