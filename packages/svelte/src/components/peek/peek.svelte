<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const PeekCard = lazyPart(() => import('@/components/peek-card.svelte'), 'PeekCard');

    // As long as a tooltip's delay, in milliseconds.
    const DELAY = 600;
</script>

<script lang="ts">
    import { isSafeUrl } from '@halogenhq/core';
    import PanelRightOpenIcon from '@lucide/svelte/icons/panel-right-open';
    import { onDestroy, type Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import Suspense from '@/components/suspense.svelte';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import PeekLoading from './peek-loading.svelte';

    // A card of the related record beside `children`, its value, which the pointer, the focus or a press opens.
    let {
        url,
        label,
        beside,
        class: className,
        children,
    }: {
        // What answers the related record's entries, as the server gave it.
        url: string | null | undefined;
        // The column's or the entry's label.
        label: string;
        // Whether the value holds a control of its own, such as a link, so that a button after it opens the card.
        beside: boolean;
        class?: string;
        children: Snippet;
    } = $props();
    const t = useTranslator();

    let open = $state(false);
    let timer: ReturnType<typeof setTimeout> | undefined;
    // The focus that comes back to the trigger as its card closes opens no other.
    let rests = false;
    onDestroy(() => clearTimeout(timer));

    function change(next: boolean) {
        clearTimeout(timer);
        rests = !next;
        open = next;
    }

    const trigger = {
        onfocus: (event: FocusEvent & { currentTarget: HTMLElement }) => {
            if (rests || !event.currentTarget.matches(':focus-visible')) return;
            timer = setTimeout(() => (open = true), DELAY);
        },
        onblur: () => {
            clearTimeout(timer);
            rests = false;
        },
    };
    const name = $derived(t('peek.open', { label }));
</script>

{#if !url || !isSafeUrl(url)}
    {@render children()}
{:else}
    <Popover bind:open={() => open, change} openOnHover delay={DELAY}>
        {#if beside}
            <span class="inline-flex max-w-full min-w-0 items-center gap-1">
                {@render children()}
                <PopoverTrigger aria-label={name} {...trigger}>
                    {#snippet render({ props })}
                        <Button variant="ghost" size="icon-xs" {...props} class="shrink-0 text-muted-foreground">
                            <PanelRightOpenIcon aria-hidden="true" class="rtl:-scale-x-100" />
                        </Button>
                    {/snippet}
                </PopoverTrigger>
            </span>
        {:else}
            <!-- The line is the trigger's own, since a value's inner box takes no underline or cuts it. On a card, its hit
            area stays over that of a tooltip on the next line. -->
            <PopoverTrigger
                class={cn(
                    'relative hit-area min-h-6 pointer-coarse:z-1 w-fit max-w-full min-w-0 cursor-default rounded-sm text-start before:absolute before:inset-x-0 before:bottom-0.5 before:border-b before:border-dotted before:border-muted-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring',
                    className,
                )}
                {...trigger}
            >
                {@render children()}
            </PopoverTrigger>
        {/if}
        <PopoverContent
            aria-label={name}
            align="start"
            initialFocus="none"
            class="@container w-80 max-w-[calc(100vw-2rem)] p-4"
        >
            <Suspense>
                {#snippet fallback()}<PeekLoading />{/snippet}
                <PeekCard {url}>
                    {#snippet loading()}<PeekLoading />{/snippet}
                </PeekCard>
            </Suspense>
        </PopoverContent>
    </Popover>
{/if}
