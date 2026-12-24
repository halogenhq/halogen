<script lang="ts">
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { Calendar as CalendarPrimitive, CalendarNext, CalendarPrevious } from '@ui-sdk/svelte/calendar';
    import type { ComponentProps } from 'svelte';
    import { buttonVariants, type ButtonVariants } from '@/components/ui/button';
    import { cn } from '@/lib/cn';
    import CalendarMonth from './calendar-month.svelte';

    let {
        class: className,
        months = 1,
        showOutsideDays = true,
        captionLayout = 'label',
        buttonVariant = 'ghost',
        weekdayFormat,
        value = $bindable(),
        month = $bindable(),
        children: content,
        ...props
    }: ComponentProps<typeof CalendarPrimitive> & {
        captionLayout?: 'label' | 'dropdown';
        buttonVariant?: ButtonVariants['variant'];
    } = $props();
</script>

<CalendarPrimitive
    {months}
    {showOutsideDays}
    {weekdayFormat}
    class={cn(
        'group/calendar w-fit bg-background p-2 [--cell-radius:var(--radius-md)] [--cell-size:--spacing(7)] in-data-[slot=card-content]:bg-transparent in-data-[slot=popover-content]:bg-transparent',
        className,
    )}
    bind:value
    bind:month
    {...props}
>
    {#snippet children(state)}
        {#if content}
            {@render content(state)}
        {:else}
            <div class="relative flex flex-col gap-4 md:flex-row">
                <div class="absolute inset-x-0 top-0 flex w-full items-center justify-between gap-1">
                    <CalendarPrevious
                        class={cn(
                            buttonVariants({ variant: buttonVariant }),
                            'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50',
                        )}
                    >
                        <ChevronLeftIcon class="rtl:rotate-180 size-4" />
                    </CalendarPrevious>
                    <CalendarNext
                        class={cn(
                            buttonVariants({ variant: buttonVariant }),
                            'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50',
                        )}
                    >
                        <ChevronRightIcon class="rtl:rotate-180 size-4" />
                    </CalendarNext>
                </div>
                {#each { length: months }, offset (offset)}
                    <CalendarMonth {offset} {months} {captionLayout} shortWeekdays={weekdayFormat === undefined} />
                {/each}
            </div>
        {/if}
    {/snippet}
</CalendarPrimitive>
