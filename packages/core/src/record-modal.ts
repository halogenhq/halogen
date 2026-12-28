/** @module @internal */

// The page prop that a simple resource's create or edit modal starts from, which a partial reload asks for.
export const RECORD_MODAL = 'recordModal';

// Keeps the list as it is.
export const RECORD_MODAL_VISIT = {
    only: [RECORD_MODAL],
    preserveState: true,
    preserveScroll: true,
};

// `?edit=12` for the record's route key, `?create=1` for `null`, or neither for `undefined`, keeping the list's query.
export function recordModalUrl(url: string, key?: string | null) {
    const target = new URL(url, 'http://localhost');
    const params = target.searchParams;
    params.delete('create');
    params.delete('edit');
    if (key === null) params.set('create', '1');
    else if (key !== undefined) params.set('edit', key);
    return target.pathname + target.search + target.hash;
}
