// `@halogenhq/core/screens`: the screens that a user keeps, which the assistant composed, and the data of each part,
// which loads apart from the screen, under the part's own query.
import type { SavedScreen, SavedScreenWrite, ScreenPartData } from './contract.gen';
import { requestJson } from './writes';

const screenUrl = (screensUrl: string, id: string) => `${screensUrl}/${encodeURIComponent(id)}`;

// Keeps the screen of a call, which the server reads from the conversation, never one that the browser sends.
export function saveScreen(screensUrl: string, screen: SavedScreenWrite & Required<Pick<SavedScreenWrite, 'source'>>) {
    return requestJson<SavedScreen>({ method: 'post', url: screensUrl, data: screen });
}

// Its title, its sharing, its pin, or its parts from a later call, keeping what `changes` leaves out.
export function changeScreen(screensUrl: string, id: string, changes: SavedScreenWrite) {
    return requestJson<SavedScreen>({ method: 'patch', url: screenUrl(screensUrl, id), data: changes });
}

export function deleteScreen(screensUrl: string, id: string) {
    return requestJson<void>({ method: 'delete', url: screenUrl(screensUrl, id) });
}

// A part's data at the part's `dataUrl`, with what the viewer changed of its query, such as a table's page or sort.
export function screenPartData(dataUrl: string, params?: Record<string, unknown>, signal?: AbortSignal) {
    return requestJson<ScreenPartData>({ method: 'get', url: dataUrl, params, signal });
}
