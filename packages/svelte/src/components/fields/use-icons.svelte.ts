import type { Icon as IconName, IconOptions } from '@halogenhq/core';
import { announce } from '@ui-sdk/core';
import { getJson } from '@/lib/http.svelte';
import { useTranslator } from '@/lib/i18n';

const DEBOUNCE_MS = 200;

type Found = { search: string; icons: IconName[]; page: number; total: number };

// The icons that `search` finds, a page at a time. Those of the last search stay until the next one's come.
export function useIcons(url: () => string, search: () => string) {
    const t = useTranslator();
    let found = $state.raw<Found>();
    let failed = $state(false);
    let loading: AbortController | undefined;

    async function load(page: number, before: IconName[]) {
        loading?.abort();
        const controller = new AbortController();
        loading = controller;
        const searched = search();
        const params = searched ? { search: searched, page } : { page };
        try {
            const { icons, total } = await getJson<IconOptions>(url(), { params, signal: controller.signal });
            // An answer that came as the search changed.
            if (controller.signal.aborted) return;
            failed = false;
            found = { search: searched, icons: [...before, ...icons], page, total };
            if (page > 1 || !searched) return;
            announce(total > 0 ? t('controls.results', { count: total }) : t('controls.no_results'));
        } catch {
            if (controller.signal.aborted || page > 1) return;
            found = undefined;
            failed = true;
        }
    }

    $effect(() => {
        url();
        loading?.abort();
        const timer = setTimeout(() => void load(1, []), search() ? DEBOUNCE_MS : 0);
        return () => {
            clearTimeout(timer);
            loading?.abort();
        };
    });

    return {
        get found() {
            return found;
        },
        get failed() {
            return failed;
        },
        loadMore: () => {
            if (found && found.search === search() && found.icons.length < found.total) {
                void load(found.page + 1, found.icons);
            }
        },
    };
}
