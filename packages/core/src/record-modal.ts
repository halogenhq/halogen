/** The page prop of a simple resource's list that its create or edit modal starts from, which a partial reload asks for. */
export const RECORD_MODAL = 'recordModal';

/** How a visit opens a simple resource's modal: a partial reload of its prop alone, which keeps the list as it is. */
export const RECORD_MODAL_VISIT = {
    only: [RECORD_MODAL],
    preserveState: true,
    preserveScroll: true,
};

/**
 * The path of the simple resource's list at `url` that opens its modal on the record whose route key is `key`, as
 * `?edit=12`, on a new record for `null`, as `?create=1`, or on nothing for `undefined`, keeping the list's query.
 */
export function recordModalUrl(url: string, key?: string | null) {
    const target = new URL(url, 'http://localhost');
    const params = target.searchParams;
    params.delete('create');
    params.delete('edit');
    if (key === null) params.set('create', '1');
    else if (key !== undefined) params.set('edit', key);
    return target.pathname + target.search + target.hash;
}
