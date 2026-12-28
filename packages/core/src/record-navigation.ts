import { resolveUrl } from './url';

// The parameter of a record's page that holds the query of the list that the user came from, whose order the page's
// previous and next records follow.
const LIST = 'list';

// The list that the page at `url` was opened from.
/** @internal */
export function listOf(url: string): string | undefined {
    return resolveUrl(url).searchParams.get(LIST) ?? undefined;
}

// `url` with `list`, when it leads to a page of the record at `recordUrl`. An address with a query of its own, such as
// a signed one, stays as it is.
/** @internal */
export function withList(url: string, recordUrl: string, list: string | undefined): string {
    if (list === undefined || /[?#]/.test(url)) return url;
    const target = resolveUrl(url);
    const record = resolveUrl(recordUrl);
    const isRecords = target.pathname === record.pathname || target.pathname.startsWith(`${record.pathname}/`);
    return isRecords && target.origin === record.origin ? `${url}?${LIST}=${encodeURIComponent(list)}` : url;
}

// A request of the page's own, such as a save of one section, beside the list that its address may carry.
export function withParameter(url: string, parameter: string): string {
    return `${url}${url.includes('?') ? '&' : '?'}${parameter}`;
}
