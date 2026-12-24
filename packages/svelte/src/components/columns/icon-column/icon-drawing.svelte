<script lang="ts">
    import type { Icon as IconName } from '@halogenhq/core';
    import type { LucideProps } from '@lucide/svelte';
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import CircleXIcon from '@lucide/svelte/icons/circle-x';
    import { Placeholder } from '@/components/columns/placeholder';
    import Icon from '@/components/icon.svelte';

    // The named icon, or the check or the cross of a `boolean` without one.
    let {
        name,
        boolean,
        placeholder,
        ...props
    }: Omit<LucideProps, 'name'> & {
        name: IconName | undefined;
        // `null` for any other value, whose place says that no icon has its name.
        boolean: true | false | null;
        placeholder?: string | null;
    } = $props();
</script>

{#snippet missing()}<Placeholder text={placeholder} />{/snippet}

{#if name}
    <Icon {...props} {name} missing={boolean === null ? missing : undefined} />
{:else if boolean}
    <CircleCheckIcon {...props} />
{:else}
    <CircleXIcon {...props} />
{/if}
