import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import VoucherCheckForm from './VoucherCheckForm.vue';

async function submitWith(code: string) {
  const wrapper = mount(VoucherCheckForm);

  await wrapper.get('input').setValue(code);
  await wrapper.get('form').trigger('submit');
  await flushPromises();

  return wrapper;
}

describe('VoucherCheckForm', () => {
  it('submits the typed code, without surrounding spaces', async () => {
    const wrapper = await submitWith('  fécho ');

    expect(wrapper.emitted('submit')).toEqual([['fécho']]);
  });

  it.each([
    ['empty', '', 'Saisissez un code promo.'],
    ['blank', '   ', 'Saisissez un code promo.'],
    ['too long', 'A'.repeat(65), 'Ce code promo est trop long.'],
  ])('refuses an %s code without calling the API', async (_case, code, message) => {
    const wrapper = await submitWith(code);

    expect(wrapper.emitted('submit')).toBeUndefined();
    expect(wrapper.text()).toContain(message);
  });

  it('accepts a code of exactly 64 characters', async () => {
    const wrapper = await submitWith('A'.repeat(64));

    expect(wrapper.emitted('submit')).toEqual([['A'.repeat(64)]]);
  });

  it('checks an example in one click, and shows it in the field', async () => {
    const wrapper = mount(VoucherCheckForm, { props: { examples: ['FÉCHO', 'PAIPAIR'] } });

    const chip = wrapper.findAll('.q-chip').find((chip) => chip.text() === 'PAIPAIR');
    await chip?.trigger('click');

    expect(wrapper.emitted('submit')).toEqual([['PAIPAIR']]);
    expect(wrapper.get('input').element.value).toBe('PAIPAIR');
  });

  it('shows no examples by default', () => {
    expect(mount(VoucherCheckForm).find('.q-chip').exists()).toBe(false);
  });

  it('shows that a check is running', () => {
    const wrapper = mount(VoucherCheckForm, { props: { loading: true } });

    expect(wrapper.get('button[type="submit"]').find('.q-spinner').exists()).toBe(true);
  });
});
