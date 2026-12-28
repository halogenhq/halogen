import { router } from '@inertiajs/core';
import type { SavedViewLink } from './contract.gen';
import { userStorageKey, writeJson, type StorageOwner } from './user-storage';

// From any page, which leaves a list that is open for a fresh one: it reads its layout where the view's is written. A
// view of the bare list names its first page, or the server would open the user's default view in its place.
/** @internal */
export function openSavedView(owner: StorageOwner, { listUrl, state }: SavedViewLink) {
    if (state.layout) writeJson(userStorageKey('layout', owner, listUrl), state.layout);
    router.visit(`${listUrl}?${state.query || 'page=1'}`);
}
