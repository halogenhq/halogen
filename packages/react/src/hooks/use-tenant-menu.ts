import { afterWrites, type Action, type PanelTenant, type TenantItem } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';

// What the tenant's menu and the command palette do alike.
export function useTenantMenu(tenant: PanelTenant | null | undefined) {
    const url = `${tenant?.url ?? ''}/tenant-menu`;
    const runner = useActionRunner({ slug: 'tenant-menu', resourceUrl: url });
    return {
        modal: runner.modal,
        run: (action: Action, trigger: HTMLElement | null) =>
            runner.run(action, `${url}/actions/${encodeURIComponent(action.name)}`, trigger, {
                onSuccess: () => router.flushAll(),
            }),
    };
}

// The user's other tenants, an optional prop that is asked for once `isWanted`, so that a visit never reads the user's
// memberships. It is `undefined` until it loads.
export function useTenants(isWanted: boolean): readonly TenantItem[] | undefined {
    const page = usePage();
    const { tenants } = page.props;
    // The server leaves `rescuedProps` out when it rescued none.
    const isLoaded = tenants !== undefined || new Set(page.rescuedProps).has('tenants');
    const fetching = useRef(false);
    useEffect(() => {
        if (!isWanted || isLoaded || fetching.current) return;
        fetching.current = true;
        // The page that a save in flight lands on would replace what loads before it.
        void afterWrites().then(() =>
            router.reload({ only: ['tenants'], preserveErrors: true, onFinish: () => (fetching.current = false) }),
        );
    }, [isWanted, isLoaded]);
    return isLoaded ? (tenants ?? []) : undefined;
}
