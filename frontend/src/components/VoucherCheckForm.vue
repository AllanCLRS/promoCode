<template>
  <q-form class="voucher-form" @submit="submit">
    <q-input
      v-model="code"
      label="Code promo"
      outlined
      autofocus
      autocomplete="off"
      autocapitalize="characters"
      spellcheck="false"
      lazy-rules="ondemand"
      :rules="rules"
    />

    <q-btn type="submit" color="primary" label="Vérifier" unelevated :loading="loading" />

    <div v-if="examples.length" class="examples text-grey-8">
      <span>Essayez :</span>
      <q-chip
        v-for="example in examples"
        :key="example"
        clickable
        outline
        color="primary"
        :disable="loading"
        @click="tryExample(example)"
      >
        {{ example }}
      </q-chip>
    </div>
  </q-form>
</template>

<script setup lang="ts">
import { ref } from 'vue';

const MAX_LENGTH = 64;

withDefaults(
  defineProps<{
    loading?: boolean;
    /** Codes the customer can check in one click. */
    examples?: string[];
  }>(),
  { loading: false, examples: () => [] },
);

const emit = defineEmits<{ submit: [code: string] }>();

const code = ref('');

// Same rules and messages as the API, to answer without a round trip.
const rules = [
  (value: string) => value.trim() !== '' || 'Saisissez un code promo.',
  (value: string) => value.trim().length <= MAX_LENGTH || 'Ce code promo est trop long.',
];

function submit(): void {
  emit('submit', code.value.trim());
}

function tryExample(example: string): void {
  code.value = example;
  emit('submit', example);
}
</script>

<style scoped>
/* gap rather than q-gutter-*: Quasar gutters shift the element itself with negative margins. */
.voucher-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.examples {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
}
</style>
