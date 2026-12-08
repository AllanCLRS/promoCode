/**
 * Client of POST /api/v1/check-voucher.
 *
 * Every answer the API can give becomes a typed outcome, so the UI handles each case explicitly
 * and never has to catch: only an aborted request rejects (the caller asked for it).
 */

export interface RuleCheck {
  key: string;
  label: string;
  passed: boolean;
  message: string;
}

export interface VoucherCheck {
  /** The voucher's real spelling (e.g. "FÉCHO"), whatever the customer typed. */
  code: string;
  valid: boolean;
  message: string;
  /** One per condition of the voucher, in evaluation order. */
  rules: RuleCheck[];
  checkedAt: string;
}

export type CheckVoucherOutcome =
  | { status: 'checked'; check: VoucherCheck }
  | { status: 'unknown'; message: string }
  | { status: 'invalid'; message: string }
  | { status: 'rate-limited'; message: string }
  | { status: 'unavailable'; message: string };

const ENDPOINT = `${import.meta.env.API_URL}/api/v1/check-voucher`;

const UNAVAILABLE = 'Le service est momentanément indisponible : réessayez dans un instant.';

export async function checkVoucher(
  code: string,
  signal?: AbortSignal,
): Promise<CheckVoucherOutcome> {
  let response: Response;

  try {
    response = await fetch(ENDPOINT, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
      body: JSON.stringify({ code }),
      signal: signal ?? null,
    });
  } catch (error) {
    rethrowAbort(error);

    return { status: 'unavailable', message: UNAVAILABLE };
  }

  // A proxy error page is not JSON: treat it like any unexpected answer.
  const body = await response.json().catch((error: unknown): unknown => {
    rethrowAbort(error);

    return null;
  });

  switch (response.status) {
    case 200: {
      const check = parseVoucherCheck(body);

      return check ? { status: 'checked', check } : { status: 'unavailable', message: UNAVAILABLE };
    }
    case 404:
      return { status: 'unknown', message: messageOf(body) ?? 'Ce code promo est inconnu.' };
    case 422:
      return {
        status: 'invalid',
        message: firstError(body, 'code') ?? "Ce code promo n'est pas valide.",
      };
    case 429:
      // Laravel's own message is in English, and Retry-After is not exposed to the browser by CORS.
      return {
        status: 'rate-limited',
        message: "Trop de vérifications d'affilée : réessayez dans une minute.",
      };
    default:
      return { status: 'unavailable', message: UNAVAILABLE };
  }
}

function rethrowAbort(error: unknown): void {
  if (error instanceof DOMException && error.name === 'AbortError') {
    throw error;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function messageOf(body: unknown): string | null {
  return isRecord(body) && typeof body.message === 'string' ? body.message : null;
}

function firstError(body: unknown, field: string): string | null {
  if (!isRecord(body) || !isRecord(body.errors)) {
    return null;
  }

  const errors = body.errors[field];
  const first: unknown = Array.isArray(errors) ? errors[0] : undefined;

  return typeof first === 'string' ? first : null;
}

/** The response is checked, not trusted: a malformed answer must not reach the screen. */
function parseVoucherCheck(body: unknown): VoucherCheck | null {
  if (!isRecord(body) || !isRecord(body.data)) {
    return null;
  }

  const { code, valid, message, rules, checked_at: checkedAt } = body.data;

  if (
    typeof code !== 'string' ||
    typeof valid !== 'boolean' ||
    typeof message !== 'string' ||
    typeof checkedAt !== 'string' ||
    !Array.isArray(rules)
  ) {
    return null;
  }

  const parsedRules: RuleCheck[] = [];

  for (const rule of rules as unknown[]) {
    const parsed = parseRuleCheck(rule);

    if (parsed === null) {
      return null;
    }

    parsedRules.push(parsed);
  }

  return { code, valid, message, rules: parsedRules, checkedAt };
}

function parseRuleCheck(rule: unknown): RuleCheck | null {
  if (!isRecord(rule)) {
    return null;
  }

  const { key, label, passed, message } = rule;

  return typeof key === 'string' &&
    typeof label === 'string' &&
    typeof passed === 'boolean' &&
    typeof message === 'string'
    ? { key, label, passed, message }
    : null;
}
