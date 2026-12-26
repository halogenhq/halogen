<script lang="ts">
    import type { Resource } from '@halogenhq/core';
    import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
    import { Link, usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import CreateLink from '@/components/create-link.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    let {
        resource,
        isSimple,
        size,
        icon,
    }: {
        resource: Resource;
        // A simple resource's opens a modal over the list.
        isSimple: boolean;
        size?: 'lg';
        icon?: Snippet;
    } = $props();
    const page = usePage();
    const panel = usePanel();
    const t = useTranslator();
</script>

<Button {size} class="max-w-full">
    {#snippet render({ props })}
        {#if isSimple}
            <Link {...props} href={recordModalUrl(page.url, null)} {...RECORD_MODAL_VISIT}>{@render label()}</Link>
        {:else}
            <CreateLink {...props} href={`${panel.current.path}/${resource.slug}/create`}>{@render label()}</CreateLink>
        {/if}
    {/snippet}
</Button>

{#snippet label()}
    {@render icon?.()}
    <span class="truncate">{t('resources.actions.new', { label: resource.modelLabel })}</span>
{/snippet}
