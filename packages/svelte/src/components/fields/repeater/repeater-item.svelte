<script lang="ts">
    import type { Fold } from '@halogenhq/core/list-fields';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { untrack, type Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
    import { FieldError } from '@/components/ui/field';
    import { cn } from '@/lib/cn';
    import { openOnInvalid } from '@/lib/open-on-invalid';

    let {
        heading,
        collapsible,
        collapsed,
        fold,
        compact = false,
        invalid,
        error,
        errorId,
        icon,
        handle,
        actions,
        children: fields,
    }: {
        heading: string;
        collapsible: boolean;
        collapsed: boolean;
        fold?: Fold;
        compact?: boolean;
        // One of the item's fields has an error, which expands it.
        invalid: boolean;
        // The error of the item itself, such as one that isn't an object.
        error?: string;
        errorId: string;
        // Such as a block's icon.
        icon?: Snippet;
        // In a list that reorders.
        handle?: Snippet;
        actions?: Snippet;
        children?: Snippet;
    } = $props();
    const headingId = $props.id();

    let open = $state(untrack(() => !collapsed || invalid));
    const expanded = $derived(open || !collapsible);
    // One that the item was added after folds nothing in it.
    let followed = untrack(() => fold);
    $effect.pre(() => {
        if (!fold || fold === followed) return;
        followed = fold;
        open = fold.open;
    });
    $effect.pre(() => {
        if (invalid) open = true;
    });
    const reveal = openOnInvalid(() => {
        if (expanded) return false;
        return (open = true);
    });
</script>

<Collapsible
    {@attach reveal}
    bind:open={() => expanded, (next) => (open = next === true)}
    role="group"
    aria-labelledby={headingId}
    data-invalid={invalid || undefined}
    class="rounded-lg border bg-card text-card-foreground data-invalid:border-destructive"
>
    <div class={cn('flex items-center gap-1 pe-1.5', compact ? 'py-1 ps-1.5' : 'py-1.5', !handle && 'ps-3')}>
        {@render handle?.()}
        {@render icon?.()}
        <span id={headingId} class="min-w-0 flex-1 truncate text-sm font-medium"><bdi>{heading}</bdi></span>
        {@render actions?.()}
        {#if collapsible}
            <CollapsibleTrigger aria-label={heading}>
                {#snippet render({ props })}
                    <Button {...props} type="button" variant="ghost" size="icon-sm">
                        <ChevronDownIcon
                            aria-hidden="true"
                            class={cn('transition-transform', expanded && 'rotate-180')}
                        />
                    </Button>
                {/snippet}
            </CollapsibleTrigger>
        {/if}
    </div>
    <CollapsibleContent keepMounted>
        <div class={cn('grid grid-cols-1 border-t', compact ? 'gap-1.5 p-2' : 'gap-2 p-3')}>
            {@render fields?.()}
            {#if error}<FieldError id={errorId}>{error}</FieldError>{/if}
        </div>
    </CollapsibleContent>
</Collapsible>
