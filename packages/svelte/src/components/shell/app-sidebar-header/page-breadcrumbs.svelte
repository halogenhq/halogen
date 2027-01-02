<script module lang="ts">
    // A crumb keeps its own width up to 5rem, its automatic minimum, so a long record's title gives way before the short
    // words around it.
    const CRUMB = 'w-20 min-w-auto basis-[max-content]';
</script>

<script lang="ts">
    import { backCrumb, type BreadcrumbItem as Crumb, type SubNavigationItem } from '@halogenhq/core';
    import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
    import PanelLink from '@/components/panel-link.svelte';
    import { Button } from '@/components/patterns/button';
    import {
        Breadcrumb,
        BreadcrumbItem,
        BreadcrumbLink,
        BreadcrumbList,
        BreadcrumbPage,
        BreadcrumbSeparator,
    } from '@/components/ui/breadcrumb';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import ToggleDivider from './toggle-divider.svelte';

    // A lone crumb that only repeats the page's heading is left out. Below `sm`, a link back to the page above stands
    // for them, named by that crumb's title alone, which the arrow reads as back. `withTitle` shows the page's name
    // where no crumb does, for the eye alone, since the heading has it, and leaves the link its arrow.
    let {
        title,
        breadcrumbs,
        tabs,
        afterToggle = false,
        withTitle = false,
    }: {
        title: string;
        breadcrumbs: Crumb[];
        tabs?: SubNavigationItem[];
        afterToggle?: boolean;
        withTitle?: boolean;
    } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const isLone = $derived(breadcrumbs.length === 1 && breadcrumbs[0].title === title);
    const crumbs = $derived(panel.current.withoutBreadcrumbs || isLone ? [] : breadcrumbs);
    const back = $derived(backCrumb(crumbs, tabs));
</script>

{#if crumbs.length > 0 || withTitle}
    {#if afterToggle}<ToggleDivider class="max-sm:hidden" />{/if}
    {#if crumbs.length > 0}
        <Breadcrumb
            data-halogen-breadcrumbs=""
            aria-label={t('layout.breadcrumbs')}
            class="hidden min-w-0 flex-1 sm:block"
        >
            <BreadcrumbList class="flex-nowrap">
                {#each crumbs as crumb, index (index)}
                    {#if index > 0}<BreadcrumbSeparator />{/if}
                    <BreadcrumbItem class={CRUMB}>
                        {#if index === crumbs.length - 1}
                            <BreadcrumbPage class="truncate">{crumb.title}</BreadcrumbPage>
                        {:else if crumb.href}
                            {const href = $derived(crumb.href)}
                            <BreadcrumbLink class="truncate">
                                {#snippet render({ props })}
                                    <PanelLink {...props} {href}>{crumb.title}</PanelLink>
                                {/snippet}
                            </BreadcrumbLink>
                        {:else}
                            <span class="truncate">{crumb.title}</span>
                        {/if}
                    </BreadcrumbItem>
                {/each}
            </BreadcrumbList>
        </Breadcrumb>
    {/if}
    {#if back?.href}
        {const href = $derived(back.href)}
        <!-- It gives way to the bar's buttons, which the button's own `shrink-0` wouldn't. A title without room for a word
        of it wraps out of the button's one line, which leaves the arrow. The cut takes a hit area too, so the button
        itself is a coarse pointer's target. -->
        <Button
            variant="ghost"
            size="sm"
            class="min-w-7 shrink-999 flex-wrap content-start justify-start gap-y-0 overflow-hidden px-1.5 sm:hidden pointer-coarse:h-11 pointer-coarse:min-w-11"
            aria-label={t('layout.back', { title: back.title })}
        >
            {#snippet render({ props })}
                <PanelLink {...props} {href}>
                    <span class="flex h-full items-center"><ArrowLeftIcon class="rtl:rotate-180" /></span>
                    {#if !withTitle}
                        <span class="flex h-full max-w-max min-w-0 grow basis-12 items-center">
                            <span class="truncate">{back.title}</span>
                        </span>
                    {/if}
                </PanelLink>
            {/snippet}
        </Button>
    {/if}
    {#if withTitle}
        <!-- A phone's bar has the height for two lines and little width. The room before the title is already in the
        arrow's target. -->
        <span
            aria-hidden="true"
            class={cn(
                'min-w-0 flex-1 text-sm font-medium max-sm:line-clamp-2 max-sm:leading-tight sm:truncate',
                crumbs.length > 0 && 'sm:hidden pointer-coarse:-ms-4',
            )}
        >
            {title}
        </span>
    {/if}
{/if}
