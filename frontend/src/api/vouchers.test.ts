import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { checkVoucher } from './vouchers';

const fetchMock = vi.fn<typeof fetch>();

function respond(status: number, body: unknown): void {
  fetchMock.mockResolvedValue(
    new Response(typeof body === 'string' ? body : JSON.stringify(body), {
      status,
      headers: { 'Content-Type': typeof body === 'string' ? 'text/html' : 'application/json' },
    }),
  );
}

const FECHOPAIR = {
  data: {
    code: 'FECHOPAIR',
    valid: false,
    message: "Ce code promo n'est pas valable pour le moment.",
    rules: [
      {
        key: 'weather',
        label: 'Météo',
        passed: false,
        message: 'À Lyon, il fait 4,5 °C sans soleil.',
      },
      { key: 'even_day', label: 'Jour pair', passed: true, message: 'Nous sommes le 8 décembre.' },
    ],
    checked_at: '2026-12-08T09:26:38+00:00',
  },
};

beforeEach(() => {
  fetchMock.mockReset();
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('checkVoucher', () => {
  it('posts the code as JSON to the configured API', async () => {
    respond(200, FECHOPAIR);
    const controller = new AbortController();

    await checkVoucher('fechopair', controller.signal);

    expect(fetchMock).toHaveBeenCalledExactlyOnceWith(
      'http://localhost:8000/api/v1/check-voucher',
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({ code: 'fechopair' }),
        signal: controller.signal,
      },
    );
  });

  it('returns the verdict and every condition, in order', async () => {
    respond(200, FECHOPAIR);

    expect(await checkVoucher('fechopair')).toEqual({
      status: 'checked',
      check: {
        code: 'FECHOPAIR',
        valid: false,
        message: "Ce code promo n'est pas valable pour le moment.",
        rules: [
          {
            key: 'weather',
            label: 'Météo',
            passed: false,
            message: 'À Lyon, il fait 4,5 °C sans soleil.',
          },
          {
            key: 'even_day',
            label: 'Jour pair',
            passed: true,
            message: 'Nous sommes le 8 décembre.',
          },
        ],
        checkedAt: '2026-12-08T09:26:38+00:00',
      },
    });
  });

  it('reports an unknown code with the message of the API', async () => {
    respond(404, { message: 'Ce code promo est inconnu.' });

    expect(await checkVoucher('NOPE')).toEqual({
      status: 'unknown',
      message: 'Ce code promo est inconnu.',
    });
  });

  it('reports an invalid code with the validation message of the API', async () => {
    respond(422, {
      message: 'Ce code promo est trop long.',
      errors: { code: ['Ce code promo est trop long.'] },
    });

    expect(await checkVoucher('A'.repeat(65))).toEqual({
      status: 'invalid',
      message: 'Ce code promo est trop long.',
    });
  });

  it('asks to slow down when rate limited, in French', async () => {
    respond(429, { message: 'Too Many Attempts.' });

    expect(await checkVoucher('FECHO')).toEqual({
      status: 'rate-limited',
      message: "Trop de vérifications d'affilée : réessayez dans une minute.",
    });
  });

  it.each([
    ['a server error', () => respond(500, { message: 'Server Error' })],
    ['a proxy error page', () => respond(502, '<html>Bad Gateway</html>')],
    [
      'a malformed answer',
      () => respond(200, { data: { ...FECHOPAIR.data, rules: [{ key: 'weather' }] } }),
    ],
    ['an answer without data', () => respond(200, { message: 'ok' })],
    ['a network failure', () => fetchMock.mockRejectedValue(new TypeError('Failed to fetch'))],
  ])('reports the service as unavailable on %s', async (_case, arrange) => {
    arrange();

    expect(await checkVoucher('FECHO')).toEqual({
      status: 'unavailable',
      message: 'Le service est momentanément indisponible : réessayez dans un instant.',
    });
  });

  it('rejects only when the caller aborted the request', async () => {
    fetchMock.mockRejectedValue(new DOMException('The operation was aborted.', 'AbortError'));

    await expect(checkVoucher('FECHO')).rejects.toMatchObject({ name: 'AbortError' });
  });
});
