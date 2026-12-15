import { requestJson } from '@halogenhq/core';
import { useCallback, useEffect, useState } from 'react';

type JsonOptions = {
    params?: Record<string, unknown>;
    // Whether the read waits for a write in flight rather than race it for the session, as it does unless set.
    background?: boolean;
};

// The JSON that a `GET` of `url` answers, through core's `requestJson`.
export function getJson<T>(
    url: string,
    { params, signal, background = true }: JsonOptions & { signal?: AbortSignal } = {},
): Promise<T> {
    return requestJson<T>({ method: 'get', url, params, signal }, { background });
}

type Json<T> = {
    data: T | undefined;
    error: unknown;
    loading: boolean;
    reload: () => void;
};

// The JSON that `url` answers with `params`, read as the component mounts and again when either changes, which aborts
// the read that it replaces, as unmounting does. A `null` URL reads nothing.
export function useJson<T>(url: string | null, { params, background = true }: JsonOptions = {}): Json<T> {
    const [state, setState] = useState<{ data?: T; error?: unknown; loading: boolean }>({ loading: url !== null });
    const [reads, setReads] = useState(0);
    const query = JSON.stringify(params ?? {});

    useEffect(() => {
        if (url === null) {
            setState({ loading: false });
            return;
        }
        setState({ loading: true });
        const controller = new AbortController();
        getJson<T>(url, { params: JSON.parse(query) as Record<string, unknown>, signal: controller.signal, background })
            .then((data) => setState({ data, loading: false }))
            .catch((error: unknown) => {
                if (!controller.signal.aborted) setState({ error, loading: false });
            });
        return () => controller.abort();
    }, [url, query, reads, background]);

    const reload = useCallback(() => setReads((count) => count + 1), []);
    return { data: state.data, error: state.error, loading: state.loading, reload };
}
