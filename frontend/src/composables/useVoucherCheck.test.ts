import { effectScope } from 'vue';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { checkVoucher, type CheckVoucherOutcome } from '@/api/vouchers';
import { useVoucherCheck } from './useVoucherCheck';

vi.mock('@/api/vouchers', () => ({ checkVoucher: vi.fn() }));

const checkVoucherMock = vi.mocked(checkVoucher);

/** A request that answers when the test says so, and rejects when aborted, like fetch. */
function pendingRequests() {
  const answers = new Map<string, (outcome: CheckVoucherOutcome) => void>();
  const signals = new Map<string, AbortSignal>();

  checkVoucherMock.mockImplementation(
    (code, signal) =>
      new Promise((resolve, reject) => {
        answers.set(code, resolve);
        signals.set(code, signal!);
        signal?.addEventListener('abort', () =>
          reject(new DOMException('The operation was aborted.', 'AbortError')),
        );
      }),
  );

  return {
    answer: (code: string, outcome: CheckVoucherOutcome) => answers.get(code)?.(outcome),
    signal: (code: string) => signals.get(code),
  };
}

const unknown = (message: string): CheckVoucherOutcome => ({ status: 'unknown', message });

function useInScope() {
  const scope = effectScope();
  const state = scope.run(() => useVoucherCheck())!;

  return { ...state, stop: () => scope.stop() };
}

beforeEach(() => {
  checkVoucherMock.mockReset();
});

describe('useVoucherCheck', () => {
  it('is loading while the API answers, then exposes the outcome', async () => {
    const requests = pendingRequests();
    const { outcome, loading, check } = useInScope();

    const done = check('NOPE');
    expect(loading.value).toBe(true);
    expect(outcome.value).toBeNull();

    requests.answer('NOPE', unknown('Ce code promo est inconnu.'));
    await done;

    expect(loading.value).toBe(false);
    expect(outcome.value).toEqual(unknown('Ce code promo est inconnu.'));
    expect(checkVoucherMock).toHaveBeenCalledWith('NOPE', expect.any(AbortSignal));
  });

  it('clears the previous outcome when a new check starts', async () => {
    const requests = pendingRequests();
    const { outcome, check } = useInScope();

    const first = check('A');
    requests.answer('A', unknown('A'));
    await first;

    void check('B');

    expect(outcome.value).toBeNull();
  });

  it('aborts the previous check: only the latest code is answered', async () => {
    const requests = pendingRequests();
    const { outcome, loading, check } = useInScope();

    const first = check('FECHO');
    const second = check('PAIPAIR');
    await first;

    expect(requests.signal('FECHO')?.aborted).toBe(true);
    expect(loading.value).toBe(true);

    requests.answer('PAIPAIR', unknown('PAIPAIR'));
    await second;

    expect(outcome.value).toEqual(unknown('PAIPAIR'));
    expect(loading.value).toBe(false);
  });

  it('ignores a late answer to a check that was replaced', async () => {
    // Even if a request ignores the abort, its answer must not replace the newer one.
    const answers = new Map<string, (outcome: CheckVoucherOutcome) => void>();
    checkVoucherMock.mockImplementation(
      (code) => new Promise((resolve) => answers.set(code, resolve)),
    );
    const { outcome, check } = useInScope();

    const first = check('OLD');
    const second = check('NEW');
    answers.get('NEW')?.(unknown('NEW'));
    await second;
    answers.get('OLD')?.(unknown('OLD'));
    await first;

    expect(outcome.value).toEqual(unknown('NEW'));
  });

  it('cancels the request in flight when the page goes away', () => {
    const requests = pendingRequests();
    const { check, stop } = useInScope();

    void check('FECHO');
    stop();

    expect(requests.signal('FECHO')?.aborted).toBe(true);
  });
});
