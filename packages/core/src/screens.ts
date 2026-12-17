// `@halogenhq/core/screens`: the data of each part of a screen that the assistant composed, which loads apart from the
// screen, under the part's own query. The screens' writes are the panel's visits.
import type { ScreenPartData } from './contract.gen';
import { requestJson } from './writes';

// A part's data at the part's `dataUrl`, with what the viewer changed of its query, such as a table's page or sort.
export function screenPartData(dataUrl: string, params?: Record<string, unknown>, signal?: AbortSignal) {
    return requestJson<ScreenPartData>({ method: 'get', url: dataUrl, params, signal });
}
