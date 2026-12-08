import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import type { VoucherCheck } from '@/api/vouchers';
import VoucherCheckResult from './VoucherCheckResult.vue';

const FECHOPAIR: VoucherCheck = {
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
  checkedAt: '2026-12-08T09:26:38+00:00',
};

describe('VoucherCheckResult', () => {
  it('shows the verdict with the real spelling of the code', () => {
    const wrapper = mount(VoucherCheckResult, { props: { check: FECHOPAIR } });

    const header = wrapper.get('.q-card__section');
    expect(header.text()).toContain('FECHOPAIR');
    expect(header.text()).toContain("Ce code promo n'est pas valable pour le moment.");
    expect(header.classes()).toContain('bg-negative');
  });

  it('marks a valid code as such', () => {
    const wrapper = mount(VoucherCheckResult, {
      props: { check: { ...FECHOPAIR, valid: true, message: 'Ce code promo est valable.' } },
    });

    expect(wrapper.get('.q-card__section').classes()).toContain('bg-positive');
  });

  it('lists every condition, in order, with whether it is met', () => {
    const wrapper = mount(VoucherCheckResult, { props: { check: FECHOPAIR } });

    const items = wrapper.findAll('.q-item');
    expect(items.map((item) => item.text())).toEqual([
      expect.stringContaining('Météo'),
      expect.stringContaining('Jour pair'),
    ]);
    expect(items[0]?.text()).toContain('À Lyon, il fait 4,5 °C sans soleil.');
    expect(items[0]?.get('.q-icon').classes()).toContain('text-negative');
    expect(items[1]?.get('.q-icon').classes()).toContain('text-positive');
  });

  it('handles the same rule attached twice', () => {
    const rule = FECHOPAIR.rules[1]!;
    const wrapper = mount(VoucherCheckResult, {
      props: { check: { ...FECHOPAIR, rules: [rule, rule] } },
    });

    expect(wrapper.findAll('.q-item')).toHaveLength(2);
  });

  it('says so when the code has no condition', () => {
    const wrapper = mount(VoucherCheckResult, { props: { check: { ...FECHOPAIR, rules: [] } } });

    expect(wrapper.find('.q-item').exists()).toBe(false);
    expect(wrapper.text()).toContain("Ce code promo n'a aucune condition.");
  });
});
