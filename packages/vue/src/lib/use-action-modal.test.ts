// @vitest-environment jsdom
import { http } from '@inertiajs/vue3';
import { waitFor } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { nextTick, reactive, type ComputedRef } from 'vue';
import { useActionModal } from '@/lib/use-action-modal';
import { render } from '@/test/render';

function client(data: string) {
    const mocked = vi.fn(async () => ({ status: 200, data, headers: {} }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

function modalOf(given: { action: string; loads?: boolean }) {
    const options = reactive({
        loads: true,
        resourceUrl: '/admin/posts',
        key: '12',
        open: true,
        onFailed: () => {},
        ...given,
    });
    let result!: ComputedRef<{ loading: boolean; modal?: object }>;
    render(() => {
        result = useActionModal(() => ({ ...options }));
        return () => null;
    });
    return { options, result };
}

afterEach(() => void vi.restoreAllMocks());

describe("a record's modal", () => {
    it("reads the record's action modal for the action, each time the modal opens", async () => {
        const request = client('{"heading":"Publish “Hello”?"}');
        const { options, result } = modalOf({ action: 'publish' });
        await waitFor(() =>
            expect(result.value).toEqual({
                loading: false,
                modal: { heading: 'Publish “Hello”?' },
                signal: expect.any(AbortSignal),
            }),
        );
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                method: 'get',
                url: '/admin/posts/12/action-modal',
                params: { action: 'publish' },
                headers: expect.objectContaining({ Accept: 'application/json' }),
            }),
        );
        options.open = false;
        await nextTick();
        options.open = true;
        await waitFor(() => expect(request).toHaveBeenCalledTimes(2));
    });

    it('reads nothing for a modal that shows nothing of its record', async () => {
        const request = client('{}');
        const { result } = modalOf({ action: 'archive', loads: false });
        await nextTick();
        expect(result.value).toEqual({ loading: false, signal: expect.any(AbortSignal) });
        expect(request).not.toHaveBeenCalled();
    });

    it('drops what an earlier action read of its record', async () => {
        client('{"heading":"Publish “Hello”?"}');
        const { options, result } = modalOf({ action: 'publish' });
        await waitFor(() => expect(result.value.modal).toBeDefined());
        Object.assign(options, { action: 'archive', loads: false });
        await nextTick();
        expect(result.value).toEqual({ loading: false, signal: expect.any(AbortSignal) });
    });
});
