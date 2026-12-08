<template>
  <q-card flat bordered>
    <q-card-section class="verdict text-white" :class="check.valid ? 'bg-positive' : 'bg-negative'">
      <q-icon :name="check.valid ? 'check_circle' : 'cancel'" size="lg" />
      <div>
        <div class="text-h6">{{ check.code }}</div>
        <div>{{ check.message }}</div>
      </div>
    </q-card-section>

    <q-list v-if="check.rules.length" separator>
      <!-- The same rule can be attached twice to a voucher: the index keeps keys unique. -->
      <q-item v-for="(rule, index) in check.rules" :key="`${rule.key}-${index}`">
        <q-item-section avatar>
          <q-icon
            :name="rule.passed ? 'check' : 'close'"
            :color="rule.passed ? 'positive' : 'negative'"
          />
        </q-item-section>
        <q-item-section>
          <q-item-label>{{ rule.label }}</q-item-label>
          <q-item-label caption>{{ rule.message }}</q-item-label>
        </q-item-section>
      </q-item>
    </q-list>

    <q-card-section v-else class="text-grey-8">Ce code promo n'a aucune condition.</q-card-section>
  </q-card>
</template>

<script setup lang="ts">
import type { VoucherCheck } from '@/api/vouchers';

defineProps<{ check: VoucherCheck }>();
</script>

<style scoped>
.verdict {
  display: flex;
  align-items: center;
  gap: 16px;
}
</style>
