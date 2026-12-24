<script lang="ts">
    import { colorClass, type Toggle } from '@halogenhq/core';
    import type { ComponentProps } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import { Switch } from '@/components/ui/switch';
    import { cn } from '@/lib/cn';

    // The registry's switch, whose track takes `onColor` or `offColor` where the look sets one, and whose thumb shows
    // `onIcon` or `offIcon` for the current state. A toggle field and a toggle column share it.
    let {
        checked = $bindable(),
        onIcon,
        offIcon,
        onColor,
        offColor,
        class: className,
        ...props
    }: Omit<ComponentProps<typeof Switch>, 'checked' | 'class'> &
        Pick<Toggle, 'onIcon' | 'offIcon' | 'onColor' | 'offColor'> & { checked: boolean; class?: string } = $props();
    const icon = $derived(checked ? onIcon : offIcon);
    const color = $derived(checked ? onColor : offColor);
</script>

<span class="relative inline-flex w-fit shrink-0">
    <!-- One colour at a time, since each binds the one tone that the track reads. -->
    <Switch
        bind:checked
        class={cn(color && colorClass(color, checked ? 'checked' : 'unchecked'), className)}
        {...props}
    />
    {#if icon}
        <!-- The thumb's middle: its size follows the panel's text, where its track is fixed. -->
        <span
            aria-hidden="true"
            data-slot="toggle-icon"
            class={cn(
                'pointer-events-none absolute top-1/2 flex size-2.5 -translate-1/2 rtl:translate-x-1/2 [&>svg]:size-full',
                checked ? 'start-[calc(--spacing(6)-1px)]' : 'start-[calc(--spacing(2)+1px)]',
                colorClass(color ?? (checked ? 'primary' : 'gray'), 'solidText'),
            )}
        >
            <Icon name={icon} />
        </span>
    {/if}
</span>
