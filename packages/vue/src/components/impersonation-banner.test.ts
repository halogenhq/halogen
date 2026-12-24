// @vitest-environment jsdom
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import ImpersonationBanner from '@/components/impersonation-banner.vue';
import { english } from '@/test/catalog';

async function renderBanner(impersonation: { stopUrl: string } | undefined) {
    showPage('/admin', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english },
        auth: { user: { id: 2, name: 'An Pham', email: 'an@example.com' }, impersonation },
    });
    return await render(() => h(ImpersonationBanner));
}

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('ImpersonationBanner', () => {
    it('names the user acted as, and stops with a DELETE to the stop URL once no visit is in flight', async () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        await renderBanner({ stopUrl: '/admin/impersonation' });

        expect(screen.getByRole('alert').textContent).toContain('Acting as An Pham');
        // A page that the impersonated user asked for is still on its way.
        document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit: { method: 'get' } } }));
        const stop = screen.getByRole('button', { name: 'Return to your account' });
        await fireEvent.click(stop);
        expect((stop as HTMLButtonElement).disabled, 'the button holds while the stop waits').toBe(true);
        await new Promise((resolve) => setTimeout(resolve));
        expect(remove, 'the stop waits for the page').not.toHaveBeenCalled();

        document.dispatchEvent(new CustomEvent('inertia:finish', { detail: { visit: { method: 'get' } } }));
        await vi.waitFor(() => expect(remove).toHaveBeenCalledWith('/admin/impersonation', expect.any(Object)));
    });

    it('shows nothing outside an impersonation', async () => {
        const { container } = await renderBanner(undefined);
        expect(container.childElementCount).toBe(0);
    });
});
