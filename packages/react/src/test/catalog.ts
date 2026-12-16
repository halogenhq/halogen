import { registerCatalog } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/en.json';

let hash = 0;

// The `panel.catalogUrl` of a page whose catalog holds `messages` over English's.
export function catalogOf(overrides: Record<string, string>): string {
    const url = `/admin/lang/test.js?id=${hash++}`;
    registerCatalog(url, { ...messages, ...overrides });
    return url;
}

export const english = catalogOf({});
