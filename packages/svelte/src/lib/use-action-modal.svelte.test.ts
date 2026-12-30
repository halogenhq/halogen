// @vitest-environment jsdom
import { http } from '@inertiajs/svelte';
import { waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import { useActionModal } from '@/lib/use-action-modal.svelte';
import { run } from '@/test/render';

function client(data: string) {
    const mocked = vi.fn(async () => ({ status: 200, data, headers: {} }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

function modalOf(given: { action: string; loads?: boolean }) {
    const options = $state({
        loads: true,
        resourceUrl: '/admin/posts',
        key: '12',
        open: true,
        onFailed: () => {},
        ...given,
    });
    const { result } = run(() => useActionModal(() => ({ ...options })));
    return { options, result };
}

afterEach(() => void vi.restoreAllMocks());

describe("a record's modal", () => {
    it('drops what an earlier action read of its record', async () => {
        client('{"heading":"Publish “Hello”?"}');
        const { options, result } = modalOf({ action: 'publish' });
        await waitFor(() => expect(result.current.modal).toBeDefined());
        Object.assign(options, { action: 'archive', loads: false });
        await tick();
        expect(result.current).toEqual({ loading: false, signal: expect.any(AbortSignal) });
    });
});
