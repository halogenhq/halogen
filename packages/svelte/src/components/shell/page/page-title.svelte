<script lang="ts">
    import { recordCrumb, type BreadcrumbItem, type SubNavigationItem } from '@halogenhq/core';
    import type { ComponentProps, Snippet } from 'svelte';
    import { PageHeader } from '@/components/patterns/page-header';
    import { RenderHook } from '@/components/render-hook';
    import { usePanel } from '@/lib/panel-context.svelte';
    import type { Content } from '@/types';
    import ContentBreadcrumbs from './content-breadcrumbs.svelte';
    import GuardedPart from './guarded-part.svelte';
    import PageActions from './page-actions.svelte';

    // The page's header, with what the page gives the layout for it.
    let {
        title,
        heading,
        description,
        breadcrumbs: crumbs,
        tabs,
        actions: given,
        filters: guarded,
        place,
        resetKey,
        headingProps,
        hasBreadcrumbs,
    }: {
        title: string;
        heading?: string;
        description?: Content;
        breadcrumbs: BreadcrumbItem[];
        tabs?: SubNavigationItem[];
        actions?: Snippet;
        filters?: Snippet;
        // Where the actions are, if the page has any: beside the title, in a phone's bar, which leaves their room as the
        // page scrolls so that the page doesn't move, or in a dock of a phone's window that leaves none.
        place: 'none' | 'header' | 'bar' | 'dock';
        resetKey: string;
        headingProps: ComponentProps<typeof PageHeader>['headingProps'];
        // Without a top bar that has them.
        hasBreadcrumbs: boolean;
    } = $props();
    const panel = usePanel();
    // Named above the heading below `sm`, where no breadcrumbs name it.
    const record = $derived(panel.current.withoutBreadcrumbs ? undefined : recordCrumb(crumbs, tabs));
</script>

{#snippet breadcrumbs()}<ContentBreadcrumbs {title} breadcrumbs={crumbs} {tabs} />{/snippet}

{#snippet actions()}
    {#if place === 'header'}
        <PageActions actions={given} {resetKey} />
    {:else}
        <div class="h-9 pointer-coarse:h-11"></div>
    {/if}
{/snippet}

{#snippet filters()}
    {#if guarded}<GuardedPart part={guarded} {resetKey} />{/if}
{/snippet}

<PageHeader
    data-halogen-page-header=""
    title={heading ?? title}
    {description}
    {headingProps}
    breadcrumbs={hasBreadcrumbs ? breadcrumbs : undefined}
    actions={place === 'header' || place === 'bar' ? actions : undefined}
    filters={guarded ? filters : undefined}
>
    {#snippet beforeHeading()}
        {#if record && !title.includes(record.title)}
            <p class="line-clamp-2 text-sm wrap-break-word text-muted-foreground sm:hidden print:block">
                {record.title}
            </p>
        {/if}
        <RenderHook hook="pageHeaderHeadingBefore" />
    {/snippet}
    {#snippet afterHeading()}<RenderHook hook="pageHeaderHeadingAfter" />{/snippet}
</PageHeader>
