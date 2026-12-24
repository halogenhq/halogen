import { afterWrites, type Action, type TenantItem } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/vue3';
import { computed, toValue, watchPostEffect, type ComputedRef, type MaybeRefOrGetter } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { usePanel } from '@/lib/panel-context';

// What the tenant's menu and the command palette do alike.
export function useTenantMenu() {
    const panel = usePanel();
    const url = () => `${panel.value.tenant?.url ?? ''}/tenant-menu`;
    const runner = useActionRunner(() => ({ slug: 'tenant-menu', resourceUrl: url() }));
    return {
        modal: runner.modal,
        run: (action: Action, trigger: HTMLElement | null) =>
            runner.run(action, `${url()}/actions/${encodeURIComponent(action.name)}`, trigger, {
                onSuccess: () => router.flushAll(),
            }),
    };
}

// The user's other tenants, an optional prop that is asked for once `isWanted`, so that a visit never reads the user's
// memberships. It is `undefined` until it loads.
export function useTenants(isWanted: MaybeRefOrGetter<boolean>): ComputedRef<readonly TenantItem[] | undefined> {
    const page = usePage();
    // The server leaves `rescuedProps` out when it rescued none.
    const isLoaded = computed(() => page.props.tenants !== undefined || !!page.rescuedProps?.includes('tenants'));
    let fetching = false;
    watchPostEffect(() => {
        if (!toValue(isWanted) || isLoaded.value || fetching) return;
        fetching = true;
        // The page that a save in flight lands on would replace what loads before it.
        void afterWrites().then(() =>
            router.reload({ only: ['tenants'], preserveErrors: true, onFinish: () => (fetching = false) }),
        );
    });
    return computed(() => (isLoaded.value ? (page.props.tenants ?? []) : undefined));
}
