<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import Content from '@/components/content.svelte';
    import { cn } from '@/lib/cn';
    import type { Content as Said } from '@/types';
    import InPageHeader from './in-page-header.svelte';

    // No landmark: the bar above the page is the page's banner.
    let {
        breadcrumbs,
        title,
        description,
        actions,
        filters,
        beforeHeading,
        afterHeading,
        headingProps,
        class: className,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'title'> & {
        breadcrumbs?: Snippet;
        title: Said;
        description?: Said;
        actions?: Snippet;
        filters?: Snippet;
        beforeHeading?: Snippet;
        afterHeading?: Snippet;
        // Such as the id and the attachment that the layout focuses after a visit.
        headingProps?: SvelteHTMLElements['h1'];
    } = $props();

    // The filters of a page without actions take the place of them, on the title's line where it has the room.
    const joins = $derived(!!filters && !actions);
</script>

<div class={cn('flex min-w-0 flex-col gap-1', className)} {...props}>
    {@render breadcrumbs?.()}
    {@render beforeHeading?.()}
    <!-- The actions' share of the row is the same however many fit, since their toolbar measures it. -->
    <div class={cn(joins && 'flex min-w-0 flex-wrap items-center justify-between gap-x-6 gap-y-3')}>
        <div
            class={cn(
                'grid min-w-0 gap-x-4 gap-y-0.5 sm:gap-y-1',
                actions &&
                    'grid-cols-[minmax(0,1fr)_fit-content(50%)] sm:grid-cols-[minmax(0,max-content)_minmax(min(var(--actions-width,30%),70%),1fr)]',
            )}
        >
            <h1
                {...headingProps}
                class={cn(
                    'min-w-0 self-center text-[1.75rem]/8.5 font-semibold tracking-tight wrap-anywhere outline-none sm:text-3xl',
                    headingProps?.class,
                )}
            >
                <bdi><Content of={title} /></bdi>
            </h1>
            {#if actions}
                <!--
                    Level with a title of one line and its description, and there too beside a title that wraps, so that
                    the links to the next record keep their place. Two blocks that draw nothing
                    leave the space between them, which keeps `empty:` from matching. A phone has no room for the menu
                    beside the tools that arrange a dashboard.
                -->
                <div
                    data-slot="page-actions"
                    class={cn(
                        'flex max-w-full min-w-0 items-center justify-end gap-2 flex-wrap not-has-[>*]:hidden sm:col-start-2 sm:row-span-2 sm:row-start-1 sm:self-start [&>[role=group]]:min-w-0 [&>[role=group]]:flex-auto sm:[&>[role=group]]:basis-(--toolbar-width) [&>[role=group]]:justify-end max-sm:has-data-customizing:**:data-toolbar-more:hidden',
                        description && 'sm:min-h-15',
                    )}
                >
                    <InPageHeader children={actions} />
                </div>
            {/if}
            {#if description}
                <p class="col-span-full text-sm text-pretty text-muted-foreground sm:col-span-1 sm:col-start-1">
                    <Content of={description} />
                </p>
            {/if}
        </div>
        {#if joins}<div class="max-w-full min-w-0">{@render filters?.()}</div>{/if}
    </div>
    {@render afterHeading?.()}
    {#if filters && !joins}<div class="min-w-0 pt-3">{@render filters()}</div>{/if}
</div>
