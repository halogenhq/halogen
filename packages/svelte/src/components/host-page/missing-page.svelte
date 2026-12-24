<script module lang="ts">
    import { translator, type SharedProps } from '@halogenhq/core';
    import { describeMissing, hasFailedModule } from '@halogenhq/core/registry';
    import type ErrorPage from '@/pages/Error.svelte';
    import type { layout } from '@/pages/Error.svelte';

    type ErrorModule = { default: typeof ErrorPage; layout: typeof layout };

    function describe(props: SharedProps, name: string, isBroken: boolean) {
        const modules = props.panel.assetModules ?? [];
        return {
            error: { status: 404, message: '' },
            description: describeMissing(translator(props), name, modules, isBroken),
            loadFailed: isBroken || hasFailedModule(name, modules),
        };
    }

    export const layoutOfMissing = (page: ErrorModule, props: SharedProps, name: string, isBroken: boolean) =>
        page.layout({ ...props, ...describe(props, name, isBroken) });
</script>

<script lang="ts">
    // A page of the host's that no asset module registers, or whose code is broken.
    let { page, name, isBroken, props }: { page: ErrorModule; name: string; isBroken: boolean; props: SharedProps } =
        $props();
</script>

<page.default {...describe(props, name, isBroken)} />
