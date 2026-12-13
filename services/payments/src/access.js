/**
 * Admin sign-in with Cloudflare Access (free for up to 50 people): Access
 * stands in front of /admin, signs people in (for example with a one-time
 * code sent to an allowed email address), and passes a signed token in
 * `Cf-Access-Jwt-Assertion`. The Worker checks that token itself, so a
 * request that skipped Access is refused even if the route was left open.
 * Without ACCESS_TEAM_DOMAIN and ACCESS_AUD set, admin stays closed.
 */

const KEY_CACHE_MS = 10 * 60 * 1000;
let cachedKeys = { url: "", at: 0, keys: [] };

function decodePart(part) {
  const base64 = part.replace(/-/g, "+").replace(/_/g, "/");
  const text = atob(base64 + "=".repeat((4 - (base64.length % 4)) % 4));
  return Uint8Array.from(text, (char) => char.charCodeAt(0));
}

function decodeJson(part) {
  return JSON.parse(new TextDecoder().decode(decodePart(part)));
}

async function signingKeys(teamDomain, fetchImpl) {
  const url = `https://${teamDomain}/cdn-cgi/access/certs`;
  if (cachedKeys.url === url && Date.now() - cachedKeys.at < KEY_CACHE_MS) return cachedKeys.keys;
  const response = await fetchImpl(url);
  if (!response.ok) throw new Error(`Access keys: HTTP ${response.status}`);
  const { keys } = await response.json();
  cachedKeys = { url, at: Date.now(), keys: Array.isArray(keys) ? keys : [] };
  return cachedKeys.keys;
}

/** Forgets fetched keys (for tests). */
export function forgetKeys() {
  cachedKeys = { url: "", at: 0, keys: [] };
}

/**
 * The signed-in person's email if the request carries a valid Access token
 * for this application, else null.
 */
export async function adminFrom(request, env, fetchImpl = fetch, now = Date.now()) {
  const team = env.ACCESS_TEAM_DOMAIN;
  const audience = env.ACCESS_AUD;
  const token = request.headers.get("cf-access-jwt-assertion");
  if (!team || !audience || !token) return null;
  const parts = token.split(".");
  if (parts.length !== 3) return null;
  try {
    const header = decodeJson(parts[0]);
    const claims = decodeJson(parts[1]);
    if (header.alg !== "RS256") return null;
    const jwk = (await signingKeys(team, fetchImpl)).find((key) => key.kid === header.kid);
    if (!jwk) return null;
    const key = await crypto.subtle.importKey(
      "jwk",
      jwk,
      { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" },
      false,
      ["verify"],
    );
    const signed = new TextEncoder().encode(`${parts[0]}.${parts[1]}`);
    const valid = await crypto.subtle.verify(
      "RSASSA-PKCS1-v1_5",
      key,
      decodePart(parts[2]),
      signed,
    );
    if (!valid) return null;
    const audiences = Array.isArray(claims.aud) ? claims.aud : [claims.aud];
    const seconds = now / 1000;
    if (!audiences.includes(audience)) return null;
    if (claims.iss !== `https://${team}`) return null;
    if (typeof claims.exp !== "number" || claims.exp < seconds) return null;
    if (typeof claims.nbf === "number" && claims.nbf > seconds + 60) return null;
    return typeof claims.email === "string" ? claims.email : "admin";
  } catch {
    return null;
  }
}
