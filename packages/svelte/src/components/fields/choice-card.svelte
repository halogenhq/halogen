<script lang="ts">
    import { descriptionId, titleId, type Icon as IconName, type SelectOption } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import { Field, FieldContent, FieldDescription, FieldLabel, FieldTitle } from '@/components/ui/field';
    import { cn } from '@/lib/cn';

    // An option as a card, which shadcn calls a choice card: all of it chooses the option. Its title alone names the
    // control, which takes `aria-labelledby`, and the description describes it.
    let {
        id,
        option,
        description,
        icon,
        unavailable,
        class: className,
        children,
    }: {
        id: string;
        option: SelectOption;
        description?: string;
        icon?: IconName;
        unavailable: boolean;
        class?: string;
        children: Snippet;
    } = $props();
</script>

<FieldLabel for={id} class={cn('pointer-coarse:*:data-[slot=field]:py-3', className)}>
    <Field orientation="horizontal" data-disabled={unavailable || undefined}>
        {#if icon}
            <Icon
                name={icon}
                aria-hidden="true"
                class="mt-0.5 size-4 shrink-0 text-muted-foreground group-data-[disabled=true]/field:opacity-50"
            />
        {/if}
        <FieldContent class="wrap-anywhere">
            <FieldTitle id={titleId(id)}>{option.label}</FieldTitle>
            {#if description}<FieldDescription id={descriptionId(id)}>{description}</FieldDescription>{/if}
        </FieldContent>
        {@render children()}
    </Field>
</FieldLabel>
