/**
 * The payment providers the service understands. Each one verifies its own
 * webhook signature and turns its events into the same shape (see
 * `razorpay.js`), so the ledger does not depend on the provider. Adding a
 * provider means adding a module with `name`, `verify` and `parse`.
 */
import * as cashfree from "./cashfree.js";
import * as razorpay from "./razorpay.js";

export const PROVIDERS = { razorpay, cashfree };
