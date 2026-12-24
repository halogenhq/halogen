import type { Icon as IconName, IconOptions } from '@halogenhq/core';
import { announce } from '@ui-sdk/core';
import { ref, shallowRef, watch } from 'vue';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

const DEBOUNCE_MS = 200;

type Found = { search: string; icons: IconName[]; page: number; total: number };

// The icons that `search` finds, a page at a time. Those of the last search stay until the next one's come.
export function useIcons(url: () => string, search: () => string) {
    const t = useTranslator();
    const found = shallowRef<Found>();
    const failed = ref(false);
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
            failed.value = false;
            found.value = { search: searched, icons: [...before, ...icons], page, total };
            if (page > 1 || !searched) return;
            announce(total > 0 ? t('controls.results', { count: total }) : t('controls.no_results'));
        } catch {
            if (controller.signal.aborted || page > 1) return;
            found.value = undefined;
            failed.value = true;
        }
    }

    watch(
        [url, search],
        (_, __, onCleanup) => {
            loading?.abort();
            const timer = setTimeout(() => void load(1, []), search() ? DEBOUNCE_MS : 0);
            onCleanup(() => {
                clearTimeout(timer);
                loading?.abort();
            });
        },
        { immediate: true },
    );

    function loadMore() {
        const { value } = found;
        if (value && value.search === search() && value.icons.length < value.total)
            void load(value.page + 1, value.icons);
    }
    return { found, failed, loadMore };
}
