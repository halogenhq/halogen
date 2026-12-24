// @vitest-environment jsdom
import { expect, it, vi } from 'vitest';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    createInertiaApp: vi.fn(),
}));

it("gives the charts' stylesheet the page's nonce", async () => {
    const meta = document.createElement('meta');
    meta.setAttribute('property', 'csp-nonce');
    meta.nonce = 'abc';
    document.head.append(meta);
    vi.resetModules();
    await import('@/app');
    const { css } = await import('@unovis/ts/styles/css');
    expect(css`
        color: red;
    `).toBeTruthy();
    expect(document.head.querySelector<HTMLStyleElement>('style[nonce]')?.getAttribute('nonce')).toBe('abc');
});
