import { onScopeDispose, ref, shallowRef } from 'vue';
import { checkVoucher, type CheckVoucherOutcome } from '@/api/vouchers';

/**
 * State of the voucher check screen: the latest outcome, and whether a check is running.
 *
 * Only the latest check may update the screen: starting a new one aborts the previous request,
 * so a slow answer for an old code can never replace the answer for the new one.
 */
export function useVoucherCheck() {
  const outcome = shallowRef<CheckVoucherOutcome | null>(null);
  const loading = ref(false);
  let current: AbortController | null = null;

  async function check(code: string): Promise<void> {
    current?.abort();
    const controller = new AbortController();
    current = controller;

    outcome.value = null;
    loading.value = true;

    try {
      const result = await checkVoucher(code, controller.signal);

      if (current === controller) {
        outcome.value = result;
      }
    } catch (error) {
      // checkVoucher only rejects when aborted: a newer check has taken over.
      if (!controller.signal.aborted) {
        throw error;
      }
    } finally {
      if (current === controller) {
        loading.value = false;
        current = null;
      }
    }
  }

  // Leaving the page cancels the request in flight.
  onScopeDispose(() => current?.abort());

  return { outcome, loading, check };
}
