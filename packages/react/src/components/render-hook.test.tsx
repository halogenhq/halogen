// @vitest-environment jsdom
import type { RenderHookComponent, RenderHookProps } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { RenderHook } from '@/components/render-hook';

const renderHooks: RenderHookComponent[] = [
    { hook: 'sidebarNavEnd', component: 'RenderHookNotice', props: { text: 'Old URLs redirect' } },
    { hook: 'contentBefore', component: 'RenderHookNotice', props: { text: 'Elsewhere' } },
    { hook: 'sidebarNavEnd', component: 'RenderHookMissing', props: null },
];

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en', renderHooks }, translations } }),
}));

registerHalogenComponent('RenderHookNotice', () =>
    Promise.resolve({ default: ({ props }: RenderHookProps<{ text: string }>) => <p>{props.text}</p> }),
);

afterEach(cleanup);

describe('RenderHook', () => {
    it("renders the hook's components in order with their props, and tells an unregistered one", async () => {
        render(<RenderHook hook="sidebarNavEnd" />);
        expect(await screen.findByText('Old URLs redirect')).toBeTruthy();
        expect(screen.queryByText('Elsewhere')).toBeNull();
        expect(screen.getByRole('alert').textContent).toContain('RenderHookMissing');
    });

    it('renders nothing for a hook without components', () => {
        const { container } = render(<RenderHook hook="loginFormAfter" />);
        expect(container.innerHTML).toBe('');
    });
});
