import { requestJson } from '@halogenhq/core';
import { ref, shallowRef, toValue, watchPostEffect, type MaybeRefOrGetter, type Ref, type ShallowRef } from 'vue';

type JsonOptions = { params?: Record<string, unknown> };

// The JSON that a `GET` of `url` answers, through core's `requestJson`.
export function getJson<T>(url: string, { params, signal }: JsonOptions & { signal?: AbortSignal } = {}): Promise<T> {
    return requestJson<T>({ method: 'get', url, params, signal });
}

type Json<T> = {
    data: Readonly<ShallowRef<T | undefined>>;
    error: Readonly<ShallowRef<unknown>>;
    loading: Readonly<Ref<boolean>>;
    reload: () => void;
};

// The JSON that `url` answers with `params`, read once the component has mounted and again when either changes, which
// aborts the read that it replaces, as unmounting does. A `null` URL reads nothing.
export function useJson<T>(
    url: MaybeRefOrGetter<string | null>,
    { params }: { params?: MaybeRefOrGetter<Record<string, unknown> | undefined> } = {},
): Json<T> {
    const data = shallowRef<T>();
    const error = shallowRef<unknown>();
    const loading = ref(toValue(url) !== null);
    const reads = ref(0);

    watchPostEffect((onCleanup) => {
        const address = toValue(url);
        const query = toValue(params) ?? {};
        void reads.value;
        data.value = undefined;
        error.value = undefined;
        loading.value = address !== null;
        if (address === null) return;
        const controller = new AbortController();
        onCleanup(() => controller.abort());
        getJson<T>(address, { params: query, signal: controller.signal })
            .then((read) => {
                data.value = read;
                loading.value = false;
            })
            .catch((failure: unknown) => {
                if (controller.signal.aborted) return;
                error.value = failure;
                loading.value = false;
            });
    });

    return { data, error, loading, reload: () => reads.value++ };
}
