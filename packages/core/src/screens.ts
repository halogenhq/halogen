/** @module @internal */

// `@halogenhq/core/screens`: the data of each part of a screen that the assistant composed, which loads apart from the
// screen, under the part's own query. The screens' writes are the panel's visits.
import type { ScreenPartData, TableWidgetData } from './contract.gen';
import type { Translator } from './i18n';
import { keepIconNodes } from './icon-nodes';
import { cappedTotal, paginationSummary } from './table-pagination';
import { requestJson } from './writes';

// A part's data at the part's `dataUrl`, with what the viewer changed of its query, such as a table's page or sort.
// A table, a record and the figures hold their drawings themselves, as the props of a page do.
export async function screenPartData(dataUrl: string, params?: Record<string, unknown>, signal?: AbortSignal) {
    const part = await requestJson<ScreenPartData>({ method: 'get', url: dataUrl, params, signal });
    Object.values(part).forEach(keepIconNodes);
    return part;
}

// Which of its list's records a table without a pager shows, as the list's own pager says it.
export function tableRange({ records, resource }: TableWidgetData, t: Translator): string {
    return paginationSummary(records, resource, t, cappedTotal(records, resource.table.countLimit));
}
