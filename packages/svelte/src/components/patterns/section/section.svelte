<script module lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import type { Content as Said } from '@/types';
    import type { SectionVariant } from './context';

    // Names the section, which is a group that assistive technology announces by it, and the toggle that `collapsible`
    // shows in its header, so a collapsible section has one. A collapsed section keeps its content mounted, so that its
    // fields still submit.
    type SectionTitle = { title?: Said; collapsible?: false } | { title: Said; collapsible?: boolean };

    export type SectionProps = Omit<SvelteHTMLElements['div'], 'title' | 'children' | 'class'> & {
        class?: string;
        children?: Snippet;
        icon?: Snippet;
        // 3 for a section inside another, whose title sits a level down.
        headingLevel?: 2 | 3;
        description?: Said;
        // At the header's end, before a collapsible section's toggle, or under its title where the two have no room.
        actions?: Snippet;
        // Under the content, such as the section's own save.
        footer?: Snippet;
        variant?: SectionVariant;
        // On the inset surface, as a secondary card's.
        secondary?: boolean;
        // Sets the title on the page, beside the card once the section is wide enough for both and over it before. In a
        // card, or `flat`, the title sits beside the content.
        aside?: boolean;
        open?: boolean;
        defaultOpen?: boolean;
        onOpenChange?: (open: boolean) => void;
    } & SectionTitle;
</script>

<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { untrack } from 'svelte';
    import Content from '@/components/content.svelte';
    import { Button } from '@/components/patterns/button';
    import { CardAction, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
    import { cn } from '@/lib/cn';
    import { useInCard } from './context';
    import SectionBody from './section-body.svelte';
    import SectionCard from './section-card.svelte';

    let {
        title,
        icon,
        headingLevel = 2,
        description,
        actions,
        footer,
        variant = 'card',
        secondary = false,
        aside = false,
        collapsible = false,
        open = $bindable(),
        defaultOpen = true,
        onOpenChange,
        class: className,
        children,
        ...props
    }: SectionProps = $props();

    const headingId = $props.id();
    const inCard = useInCard();
    const onPage = $derived(aside && !inCard && variant !== 'flat');
    const beside = inCard === 'beside';
    // A section that folds keeps its title in the card, which has nothing else to show while it is closed.
    const besideHeader = $derived(beside && (collapsible ? '@3xl:col-start-2' : 'px-0'));
    let opened = $state(untrack(() => defaultOpen));
    const expanded = $derived(!collapsible || (open ?? opened));

    function toggle(next: boolean) {
        opened = next;
        open = next;
        onOpenChange?.(next);
    }
</script>

{#snippet card(content: Snippet)}
    <SectionCard {variant} class={secondary ? 'bg-muted' : undefined} footer={expanded ? footer : undefined}>
        {@render content()}
    </SectionCard>
{/snippet}

{#snippet body()}<SectionBody {children} />{/snippet}

{#snippet parts()}
    {#if title || description || actions || collapsible}
        <CardHeader class={cn('gap-y-0', onPage && 'px-0 @3xl:pt-4', besideHeader)}>
            <div
                class={cn(
                    'flex min-w-0 flex-wrap justify-between gap-x-4 gap-y-2',
                    description ? 'items-start' : 'items-center self-center',
                )}
            >
                <div class="flex min-w-0 flex-col gap-1">
                    {#if title}
                        <CardTitle
                            class={cn('font-semibold', variant !== 'flat' && 'group-data-[size=sm]/card:text-base')}
                        >
                            <svelte:element
                                this={headingLevel === 3 ? 'h3' : 'h2'}
                                id={headingId}
                                class="flex items-center gap-2 [&_svg]:size-4 [&_svg]:shrink-0"
                            >
                                {@render icon?.()}
                                <Content of={title} />
                            </svelte:element>
                        </CardTitle>
                    {/if}
                    {#if description}
                        <CardDescription><Content of={description} /></CardDescription>
                    {/if}
                </div>
                {#if actions}<div class="flex shrink-0 items-center gap-2">{@render actions()}</div>{/if}
            </div>
            {#if collapsible}
                <CardAction class={cn('row-span-1', description ? '-mt-0.75' : 'self-center')}>
                    <CollapsibleTrigger>
                        {#snippet render({ props })}
                            <Button {...props} type="button" variant="ghost" size="icon-sm" aria-labelledby={headingId}>
                                <ChevronDownIcon
                                    aria-hidden="true"
                                    class={cn('transition-transform', expanded && 'rotate-180')}
                                />
                            </Button>
                        {/snippet}
                    </CollapsibleTrigger>
                </CardAction>
            {/if}
        </CardHeader>
    {/if}
    <CollapsibleContent keepMounted class={cn('min-w-0', beside && '@3xl:col-start-2')}>
        {#if onPage}{@render card(body)}{:else}{@render body()}{/if}
    </CollapsibleContent>
{/snippet}

{#snippet inside()}
    {#if aside}
        <div class="grid gap-4 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,2fr)]">
            {@render parts()}
        </div>
    {:else}
        {@render parts()}
    {/if}
{/snippet}

<Collapsible
    role={title ? 'group' : undefined}
    aria-labelledby={title ? headingId : undefined}
    {...props}
    bind:open={() => expanded, toggle}
    data-halogen-section=""
    data-halogen-state={expanded ? 'expanded' : 'collapsed'}
    class={cn('@container min-w-0', className)}
>
    {#if beside}
        <div
            class="grid gap-x-6 gap-y-4 text-sm [--card-spacing:0px] @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)] @3xl:[--card-spacing:--spacing(4)]"
        >
            {@render parts()}
            {#if footer && expanded}
                <div class="flex flex-wrap items-center gap-2 px-(--card-spacing) @3xl:col-start-2">
                    {@render footer()}
                </div>
            {/if}
        </div>
    {:else if onPage}
        <div class="grid gap-x-6 gap-y-3 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)]">{@render parts()}</div>
    {:else}
        {@render card(inside)}
    {/if}
</Collapsible>
