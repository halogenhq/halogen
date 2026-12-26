<script module lang="ts">
    // Starts the name of an icon of the host's asset module.
    const CUSTOM = 'custom:';
</script>

<script lang="ts">
    import { iconNode, reportUndrawnIcon, type Icon as IconName } from '@halogenhq/core';
    import { registeredIcon, type IconNode } from '@halogenhq/core/registry';
    import { Icon as NodeIcon, type LucideIconNode, type LucideProps } from '@lucide/svelte';
    import type { Snippet } from 'svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    // An icon is drawn from the server's drawing, lucide's or an icon set's, and a host's as lucide draws its own. A name
    // without a drawing shows `missing`, or keeps the icon's place empty and is reported.
    let { name, missing, class: className, ...props }: LucideProps & { name: IconName; missing?: Snippet } = $props();

    const hydrated = useIsHydrated();

    // The server runs no asset module, so the browser draws a host's icons.
    const drawing = $derived.by((): IconNode | undefined => {
        const kept = iconNode(name);
        if (kept || !name.startsWith(CUSTOM)) return kept;
        return hydrated.current ? registeredIcon(name.slice(CUSTOM.length)) : undefined;
    });
    const isMissing = $derived(!drawing && (hydrated.current || !name.startsWith(CUSTOM)));

    $effect(() => {
        if (isMissing && hydrated.current && !missing) reportUndrawnIcon(name);
    });
</script>

{#if drawing}
    <!-- Lucide takes the name for the class that its own components have. -->
    <NodeIcon
        icon={{
            name: name.startsWith(CUSTOM) ? undefined : name,
            node: drawing as LucideIconNode[],
        }}
        class={className}
        aria-hidden="true"
        {...props}
    />
{:else if isMissing && missing}
    {@render missing()}
{:else}
    <svg aria-hidden="true" width="24" height="24" class={className}></svg>
{/if}
