// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { afterEach, expect, it } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import UpdatePasswordForm from '@/components/update-password-form.vue';

afterEach(cleanup);

it('groups its fields under its title', async () => {
    await render(() => h(UpdatePasswordForm));
    const section = screen.getByRole('group', { name: 'Update password' });
    expect(section.hasAttribute('data-halogen-section')).toBe(true);
    expect(section.querySelectorAll('input[type="password"]')).toHaveLength(3);
    expect(screen.getByRole('heading', { level: 2, name: 'Update password' })).toBeTruthy();
});
