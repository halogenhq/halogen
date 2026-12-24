<script module lang="ts">
    import type { IconNode } from '@halogenhq/core/registry';

    // Starts the name of an icon of the host's asset module.
    const CUSTOM = 'custom:';

    // Lucide's drawings that no response carried, such as one that only a host's component names, each once for the
    // session.
    const lucide = new Map<string, Promise<IconNode | undefined>>();

    function lucideNode(name: string) {
        let loading = lucide.get(name);
        if (!loading) {
            loading = import('@/lib/lucide-icons').then(({ loadLucideNode }) => loadLucideNode(name));
            lucide.set(name, loading);
            loading.catch(() => lucide.delete(name));
        }
        return loading;
    }
</script>

<script lang="ts">
    import { iconNode, type Icon as IconName } from '@halogenhq/core';
    import { registeredIcon } from '@halogenhq/core/registry';
    import { Icon as NodeIcon, type LucideIconNode, type LucideProps } from '@lucide/svelte';
    import type { Snippet } from 'svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    // An icon is drawn from the server's drawing, lucide's or an icon set's, and a host's as lucide draws its own. A
    // name that no response carried the drawing of, such as one that only a host's component gives, loads in the browser,
    // and its place keeps the icon's size meanwhile. `missing` shows for a name that no asset module registers and lucide
    // doesn't have.
    let { name, missing, class: className, ...props }: LucideProps & { name: IconName; missing?: Snippet } = $props();

    const hydrated = useIsHydrated();
    let loaded = $state.raw<{ name: string; node?: IconNode }>();

    // The server runs no asset module, so the browser draws a host's icons.
    const drawing = $derived.by((): IconNode | undefined => {
        const kept = iconNode(name);
        if (kept) return kept;
        if (name.startsWith(CUSTOM)) return hydrated.current ? registeredIcon(name.slice(CUSTOM.length)) : undefined;
        return loaded?.name === name ? loaded.node : undefined;
    });
    const isMissing = $derived(hydrated.current && (name.startsWith(CUSTOM) || loaded?.name === name));

    $effect(() => {
        const wanted = name;
        if (wanted.startsWith(CUSTOM) || iconNode(wanted)) return;
        void lucideNode(wanted).then(
            (node) => (loaded = { name: wanted, node }),
            () => (loaded = { name: wanted }),
        );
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
