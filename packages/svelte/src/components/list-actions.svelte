<script lang="ts">
    import type { ResourcesIndexProps, WithOnceProps } from '@halogenhq/core';
    import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
    import { Link, usePage } from '@inertiajs/svelte';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import { ResourceHeaderActions } from '@/components/actions/header-actions';
    import CreateLink from '@/components/create-link.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The header's actions of a resource's list. A simple resource's Create opens its modal over the list.
    const page = usePage<WithOnceProps<ResourcesIndexProps, 'resource'>>();
    const panel = usePanel();
    const t = useTranslator();
    const list = $derived(page.props);
</script>

{#snippet primary()}
    <Button size="lg">
        {#snippet render({ props })}
            {#if list.simple}
                <Link {...props} href={recordModalUrl(page.url, null)} {...RECORD_MODAL_VISIT}>{@render label()}</Link>
            {:else}
                <CreateLink {...props} href={`${panel.current.path}/${list.resource.slug}/create`}>
                    {@render label()}
                </CreateLink>
            {/if}
        {/snippet}
    </Button>
{/snippet}

{#snippet label()}
    <PlusIcon data-icon="inline-start" />
    {t('resources.actions.new', { label: list.resource.modelLabel })}
{/snippet}

<ResourceHeaderActions
    resource={list.resource}
    actions={list.headerActions}
    states={list.actionStates}
    deepLinks
    primary={list.canCreate ? primary : undefined}
/>
