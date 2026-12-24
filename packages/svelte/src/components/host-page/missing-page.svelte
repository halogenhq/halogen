<script module lang="ts">
    import { translator, type SharedProps } from '@halogenhq/core';
    import { describeMissing, hasFailedModule } from '@halogenhq/core/registry';
    import ErrorPage, { layout } from '@/pages/Error.svelte';

    function describe(props: SharedProps, name: string, isBroken: boolean) {
        const modules = props.panel.assetModules ?? [];
        return {
            error: { status: 404, message: '' },
            description: describeMissing(translator(props), name, modules, isBroken),
            loadFailed: isBroken || hasFailedModule(name, modules),
        };
    }

    export const layoutOfMissing = (props: SharedProps, name: string, isBroken: boolean) =>
        layout({ ...props, ...describe(props, name, isBroken) });
</script>

<script lang="ts">
    // A page of the host's that no asset module registers, or whose code is broken.
    let { name, isBroken, props }: { name: string; isBroken: boolean; props: SharedProps } = $props();
</script>

<ErrorPage {...describe(props, name, isBroken)} />
