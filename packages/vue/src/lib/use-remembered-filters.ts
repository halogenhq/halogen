import { rememberedQuery, rememberQuery, type DashboardProps } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/vue3';
import { onMounted, watch } from 'vue';

// The panel's links to the dashboard carry the filters last applied, so only a redirect, or an address that the browser
// loads, arrives without them and returns to them (D22); applying none forgets them.
export function useRememberedFilters(options: () => Pick<DashboardProps, 'dashboard' | 'filterErrors'>) {
    const page = usePage();
    let restored = false;
    function remember() {
        const { dashboard, filterErrors } = options();
        if (!dashboard) return;
        if (!dashboard.persistFilters) return rememberQuery('dashboard', page.props, dashboard.url, '');
        const current = filtersQuery(window.location.search);
        if (!restored) {
            restored = true;
            const stored = rememberedQuery('dashboard', page.props, dashboard.url);
            if (current === '' && stored) {
                router.visit(`${dashboard.url}?${stored}`, {
                    preserveState: true,
                    preserveScroll: true,
                    replace: true,
                });
                return;
            }
        }
        if (current === '' || Object.keys(filterErrors ?? {}).length === 0)
            rememberQuery('dashboard', page.props, dashboard.url, current);
    }
    onMounted(remember);
    watch(() => page.url, remember, { flush: 'post' });
}

function filtersQuery(search: string) {
    const params = new URLSearchParams(search);
    return new URLSearchParams([...params].filter(([name]) => name.startsWith('filters['))).toString();
}
