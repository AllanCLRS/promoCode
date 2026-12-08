import { flushPromises, mount } from '@vue/test-utils';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { checkVoucher, type CheckVoucherOutcome } from '@/api/vouchers';
import CheckVoucherPage from './CheckVoucherPage.vue';

vi.mock('@/api/vouchers', () => ({ checkVoucher: vi.fn() }));

const checkVoucherMock = vi.mocked(checkVoucher);

async function checkCode(code: string, outcome: CheckVoucherOutcome) {
  checkVoucherMock.mockResolvedValue(outcome);
  const wrapper = mount(CheckVoucherPage);

  await wrapper.get('input').setValue(code);
  await wrapper.get('form').trigger('submit');
  await flushPromises();

  return wrapper;
}

beforeEach(() => {
  checkVoucherMock.mockReset();
});

describe('CheckVoucherPage', () => {
  it('shows the verdict of the API, condition by condition', async () => {
    const wrapper = await checkCode('paipair', {
      status: 'checked',
      check: {
        code: 'PAIPAIR',
        valid: true,
        message: 'Ce code promo est valable.',
        rules: [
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

    expect(checkVoucherMock).toHaveBeenCalledWith('paipair', expect.any(AbortSignal));
    expect(wrapper.text()).toContain('PAIPAIR');
    expect(wrapper.text()).toContain('Ce code promo est valable.');
    expect(wrapper.get('.q-item').text()).toContain('Nous sommes le 8 décembre.');
  });

  it.each([
    ['unknown', 'Ce code promo est inconnu.', 'search_off'],
    ['invalid', 'Ce code promo est trop long.', 'error_outline'],
    [
      'rate-limited',
      "Trop de vérifications d'affilée : réessayez dans une minute.",
      'hourglass_empty',
    ],
    ['unavailable', 'Le service est momentanément indisponible.', 'cloud_off'],
  ] as const)('explains a %s answer in a banner', async (status, message, icon) => {
    const wrapper = await checkCode('FECHO', { status, message });

    const banner = wrapper.get('.q-banner');
    expect(banner.text()).toContain(message);
    expect(banner.get('.q-icon').text()).toBe(icon);
  });

  it('offers the demo vouchers in one click', async () => {
    checkVoucherMock.mockResolvedValue({ status: 'unknown', message: 'x' });
    const wrapper = mount(CheckVoucherPage);

    expect(wrapper.findAll('.q-chip').map((chip) => chip.text())).toEqual([
      'FÉCHO',
      'PAIPAIR',
      'FECHOPAIR',
    ]);

    await wrapper.findAll('.q-chip')[2]?.trigger('click');

    expect(checkVoucherMock).toHaveBeenCalledWith('FECHOPAIR', expect.any(AbortSignal));
  });

  it('shows that a check is running', async () => {
    checkVoucherMock.mockReturnValue(new Promise(() => {}));
    const wrapper = mount(CheckVoucherPage);

    await wrapper.get('input').setValue('FECHO');
    await wrapper.get('form').trigger('submit');
    await flushPromises();

    expect(wrapper.get('button[type="submit"]').find('.q-spinner').exists()).toBe(true);
    expect(wrapper.find('.q-banner').exists()).toBe(false);
  });
});
