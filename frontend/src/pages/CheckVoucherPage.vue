<template>
  <q-page class="row justify-center q-pa-md">
    <div class="check-voucher">
      <div>
        <h1 class="text-h5 q-my-none">Vérifier un code promo</h1>
        <p class="text-grey-8 q-mt-sm q-mb-none">
          Nous vérifions si votre code est utilisable maintenant, condition par condition.
        </p>
      </div>

      <VoucherCheckForm :loading="loading" :examples="EXAMPLES" @submit="check" />

      <!-- Announced by screen readers as soon as it changes. -->
      <div aria-live="polite">
        <VoucherCheckResult v-if="outcome?.status === 'checked'" :check="outcome.check" />
        <q-banner v-else-if="outcome" rounded :class="BANNERS[outcome.status].class">
          <template #avatar>
            <q-icon :name="BANNERS[outcome.status].icon" />
          </template>
          {{ outcome.message }}
        </q-banner>
      </div>
    </div>
  </q-page>
</template>

<script setup lang="ts">
import type { CheckVoucherOutcome } from '@/api/vouchers';
import VoucherCheckForm from '@/components/VoucherCheckForm.vue';
import VoucherCheckResult from '@/components/VoucherCheckResult.vue';
import { useVoucherCheck } from '@/composables/useVoucherCheck';

// The demo vouchers seeded by the backend.
const EXAMPLES = ['FÉCHO', 'PAIPAIR', 'FECHOPAIR'];

const BANNERS: Record<
  Exclude<CheckVoucherOutcome['status'], 'checked'>,
  { icon: string; class: string }
> = {
  unknown: { icon: 'search_off', class: 'bg-orange-1 text-orange-10' },
  invalid: { icon: 'error_outline', class: 'bg-orange-1 text-orange-10' },
  'rate-limited': { icon: 'hourglass_empty', class: 'bg-blue-grey-1 text-blue-grey-10' },
  unavailable: { icon: 'cloud_off', class: 'bg-red-1 text-red-10' },
};

const { outcome, loading, check } = useVoucherCheck();
</script>

<style scoped>
.check-voucher {
  display: flex;
  flex-direction: column;
  gap: 24px;
  width: 100%;
  max-width: 560px;
  padding: 50px;

  @media screen and (max-width: 900px) {
    padding: 10px;
  }
}
</style>
