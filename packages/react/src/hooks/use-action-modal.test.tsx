// @vitest-environment jsdom
import { http, usePage } from '@inertiajs/react';
import { cleanup, renderHook, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useActionModal } from '@/hooks/use-action-modal';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

const resourceUrl = '/admin/posts';

function client(request: (config: { url: string; params?: Record<string, unknown> }) => Promise<unknown>) {
    const mocked = vi.fn(request);
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        component: 'Halogen/Resources/Index',
        version: '1',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const options = { loads: true, resourceUrl, key: '12', open: true, onFailed: () => {} };

describe("a runner's one modal", () => {
    it('drops what an earlier action read of its record', async () => {
        client(async () => ({ status: 200, data: '{"heading":"Publish “Hello”?"}', headers: {} }));
        const { result, rerender } = renderHook(
            (action: { action: string; loads: boolean }) => useActionModal({ ...options, ...action }),
            { initialProps: { action: 'publish', loads: true } },
        );
        await waitFor(() => expect(result.current.modal).toBeDefined());

        rerender({ action: 'archive', loads: false });
        expect(result.current).toEqual({ loading: false, signal: expect.any(AbortSignal) });
    });
});
