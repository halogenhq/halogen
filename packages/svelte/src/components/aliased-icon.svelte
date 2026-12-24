<script lang="ts">
    import type { IconAlias } from '@halogenhq/core';
    import type { LucideIcon, LucideProps } from '@lucide/svelte';
    import Icon from '@/components/icon.svelte';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The icon that the panel's `icons` gives the place, or `fallback`.
    let { alias, fallback: Fallback, ...props }: LucideProps & { alias: IconAlias; fallback: LucideIcon } = $props();
    const panel = usePanel();
    const name = $derived(panel.current.icons?.[alias]);
</script>

{#if name}<Icon {...props} {name} />{:else}<Fallback {...props} />{/if}
