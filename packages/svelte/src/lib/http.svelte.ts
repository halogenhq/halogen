import { requestJson } from '@halogenhq/core';

type JsonOptions = { params?: Record<string, unknown> };

// The JSON that a `GET` of `url` answers, through core's `requestJson`.
export function getJson<T>(url: string, { params, signal }: JsonOptions & { signal?: AbortSignal } = {}): Promise<T> {
    return requestJson<T>({ method: 'get', url, params, signal });
}

type Json<T> = {
    readonly data: T | undefined;
    readonly error: unknown;
    readonly loading: boolean;
    reload: () => void;
};

// The JSON that `url` answers with `params`, read once the component has mounted and again when either changes, which
// aborts the read that it replaces, as unmounting does. A `null` URL reads nothing.
export function useJson<T>(
    url: () => string | null,
    { params }: { params?: () => Record<string, unknown> | undefined } = {},
): Json<T> {
    let data = $state.raw<T>();
    let error = $state.raw<unknown>();
    let loading = $state(url() !== null);
    let reads = $state(0);

    // By value, so that the same URL and parameters from another object read nothing again.
    const address = $derived(url());
    const query = $derived(JSON.stringify(params?.() ?? {}));

    $effect(() => {
        void reads;
        data = undefined;
        error = undefined;
        loading = address !== null;
        if (address === null) return;
        const controller = new AbortController();
        getJson<T>(address, { params: JSON.parse(query) as Record<string, unknown>, signal: controller.signal })
            .then((read) => {
                data = read;
                loading = false;
            })
            .catch((failure: unknown) => {
                if (controller.signal.aborted) return;
                error = failure;
                loading = false;
            });
        return () => controller.abort();
    });

    return {
        get data() {
            return data;
        },
        get error() {
            return error;
        },
        get loading() {
            return loading;
        },
        reload: () => reads++,
    };
}
