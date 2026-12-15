/** The store in memory, for tests and local trials. Same methods as `d1.js`. */
export class MemoryStore {
  payments = new Map();
  refunds = new Map();
  events = new Set();
  requests = new Map();
  adjustments = [];
  feedback = new Map();

  async claimEvent(provider, eventId) {
    const key = `${provider}:${eventId}`;
    if (this.events.has(key)) return false;
    this.events.add(key);
    return true;
  }
  async getPayment(provider, paymentId) {
    const found = this.payments.get(`${provider}:${paymentId}`);
    return found ? { ...found } : null;
  }
  async putPayment(payment) {
    this.payments.set(`${payment.provider}:${payment.paymentId}`, { ...payment });
  }
  async putRefund(refund) {
    const key = `${refund.provider}:${refund.refundId}`;
    const known = this.refunds.get(key);
    // A processed refund never goes back to pending.
    const status = known?.status === "processed" ? "processed" : refund.status;
    this.refunds.set(key, { ...refund, status });
  }
  async refundsFor(provider, paymentId) {
    return [...this.refunds.values()].filter(
      (refund) => refund.provider === provider && refund.paymentId === paymentId,
    );
  }
  async listPayments() {
    return [...this.payments.values()].map((payment) => ({ ...payment }));
  }
  async addRequest(request) {
    this.requests.set(request.id, { ...request });
  }
  async getRequest(id) {
    const found = this.requests.get(id);
    return found ? { ...found } : null;
  }
  async updateRequest(id, changes) {
    const found = this.requests.get(id);
    if (!found) return false;
    this.requests.set(id, { ...found, ...changes });
    return true;
  }
  async listRequests() {
    return [...this.requests.values()].map((request) => ({ ...request }));
  }
  async countRequestsSince(ipHash, sinceIso) {
    return [...this.requests.values()].filter(
      (request) => request.ipHash === ipHash && request.createdAt >= sinceIso,
    ).length;
  }
  async addAdjustment(adjustment) {
    this.adjustments.push({ ...adjustment });
  }
  async listAdjustments() {
    return this.adjustments.map((adjustment) => ({ ...adjustment }));
  }
  async addFeedback(item) {
    this.feedback.set(item.id, { ...item });
  }
  async listFeedback(status = null) {
    return [...this.feedback.values()]
      .filter((item) => !status || item.status === status)
      .sort((a, b) => (a.createdAt < b.createdAt ? 1 : a.createdAt > b.createdAt ? -1 : 0))
      .map((item) => ({ ...item }));
  }
  async updateFeedback(id, changes) {
    const found = this.feedback.get(id);
    if (!found) return false;
    this.feedback.set(id, { ...found, ...changes });
    return true;
  }
  async countFeedbackSince(ipHash, sinceIso) {
    return [...this.feedback.values()].filter(
      (item) => item.ipHash === ipHash && item.createdAt >= sinceIso,
    ).length;
  }
}
