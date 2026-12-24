<script lang="ts">
    import { colorClass, type SelectOption, type ToggleButtons } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import { ToggleGroupItem } from '@/components/ui/toggle-group';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { body } from '@/lib/body';
    import { cn } from '@/lib/cn';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    let {
        component,
        option,
        joined,
        invalid,
    }: { component: ToggleButtons; option: SelectOption; joined: boolean; invalid: boolean } = $props();
    const hydrated = useIsHydrated();
    const icon = $derived(component.icons?.[option.value]);
    const tooltip = $derived(component.tooltips?.[option.value]);
</script>

{#snippet button(props: object)}
    <ToggleGroupItem
        {...props}
        value={option.value}
        disabled={component.disabledOptions?.includes(option.value) || undefined}
        aria-invalid={invalid}
        class={cn(
            colorClass(component.colors?.[option.value] ?? 'primary', 'pressed'),
            // The item stays focusable when disabled, so it carries data-disabled rather than :disabled.
            'data-disabled:opacity-50',
            // Animating padding and shared borders would measure a partially joined row.
            component.grouped && 'transition-colors',
            (component.fullWidth || component.columns) && 'flex-1',
            joined && 'max-sm:flex-1',
            // Columns filled top to bottom flow blocks, which an inline button isn't.
            component.columns && component.gridDirection === 'column' && 'flex w-full',
        )}
    >
        {#if icon}
            <Icon
                name={icon}
                aria-hidden="true"
                data-icon={component.hiddenButtonLabels ? undefined : 'inline-start'}
            />
        {/if}
        <span class={cn(component.hiddenButtonLabels && 'sr-only')}>{option.label}</span>
    </ToggleGroupItem>
{/snippet}

{#if tooltip}
    <Tooltip>
        <TooltipTrigger>
            {#snippet render({ props })}{@render button(props)}{/snippet}
        </TooltipTrigger>
        <!-- In place, it would be the group's last child and take the joined buttons' end corners. -->
        <TooltipContent container={hydrated.current ? body : undefined}>{tooltip}</TooltipContent>
    </Tooltip>
{:else}
    {@render button({})}
{/if}
