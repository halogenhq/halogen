<script lang="ts">
    import { fieldUrl, iconLabel, type FieldProps, type Icon as IconName, type IconPicker } from '@halogenhq/core';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { ClearButton } from '@/components/fields/select-parts';
    import Icon from '@/components/icon.svelte';
    import SelectButton from '@/components/patterns/select.svelte';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import IconOptions from './icon-options.svelte';

    // The icons load as the picker opens. Its rows share the width that a narrow place, or a scrollbar, leaves them.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        optionsUrl,
        path,
        recordKey,
    }: FieldProps<IconPicker> & { optionsUrl: string; path: string; recordKey?: string } = $props();
    const t = useTranslator();
    let box: HTMLElement;
    let open = $state(false);
    const chosen = $derived(typeof value === 'string' && value !== '' ? (value as IconName) : null);
    const clearable = $derived(component.nullable && !component.required && chosen !== null && !disabled);

    function choose(icon: string) {
        onChange(icon);
        open = false;
    }

    function clear() {
        onChange(null);
        box.querySelector<HTMLElement>('[aria-haspopup]')?.focus();
    }
</script>

<div bind:this={box} class="relative">
    <Popover bind:open>
        <PopoverTrigger>
            {#snippet render({ props })}
                <SelectButton
                    {...props}
                    {id}
                    type="button"
                    {disabled}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                    class="max-md:text-base"
                    onblur={onBlur}
                >
                    {#if chosen === null}
                        <span class="truncate text-muted-foreground">
                            {component.placeholder ?? t('forms.fields.icon.pick')}
                        </span>
                    {:else}
                        <span class={cn('flex min-w-0 items-center gap-2', clearable && 'pe-8')}>
                            <Icon name={chosen} aria-hidden="true" class="size-4 shrink-0">
                                {#snippet missing()}{/snippet}
                            </Icon>
                            <span class="truncate">{iconLabel(chosen)}</span>
                        </span>
                    {/if}
                    {#if !disabled}<ChevronDownIcon class="text-muted-foreground" />{/if}
                </SelectButton>
            {/snippet}
        </PopoverTrigger>
        <PopoverContent align="start" class="w-auto max-w-(--available-width) gap-2 p-2">
            <IconOptions
                url={fieldUrl(optionsUrl, path, 'options', recordKey)}
                label={component.label}
                {chosen}
                onSelect={choose}
            />
        </PopoverContent>
    </Popover>
    {#if clearable}<ClearButton aria-label={t('forms.fields.icon.clear')} onclick={clear} />{/if}
</div>
