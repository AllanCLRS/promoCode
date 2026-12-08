import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import EssentialLink from './EssentialLink.vue';

describe('EssentialLink', () => {
  it('renders a Quasar item linking to the given page', () => {
    const wrapper = mount(EssentialLink, {
      props: { label: 'Docs', caption: 'quasar.dev', link: 'https://quasar.dev', icon: 'school' },
    });

    const item = wrapper.get('a.q-item');
    expect(item.attributes('href')).toBe('https://quasar.dev');
    expect(item.text()).toContain('Docs');
    expect(item.text()).toContain('quasar.dev');
    expect(wrapper.find('.q-icon').exists()).toBe(true);
  });

  it('shows no icon when none is given', () => {
    const wrapper = mount(EssentialLink, { props: { label: 'Docs' } });

    expect(wrapper.find('.q-icon').exists()).toBe(false);
    expect(wrapper.get('a.q-item').attributes('href')).toBe('#');
  });
});
