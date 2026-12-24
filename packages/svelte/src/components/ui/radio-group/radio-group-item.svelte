<script lang="ts">
    import { Radio as RadioPrimitive, RadioIndicator as RadioIndicatorPrimitive } from '@ui-sdk/svelte/radio';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof RadioPrimitive> = $props();
</script>

<RadioPrimitive
    class={cn(
        'group/radio-group-item peer relative flex aspect-square size-4 shrink-0 rounded-full border border-input outline-none group-has-[:focus-visible]/field-label:ring-0 group-has-[:focus-visible]/field-label:not-data-checked:border-input after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 aria-invalid:aria-checked:border-primary dark:bg-input/30 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground group-has-[:focus-visible]/field-label:data-checked:border-primary dark:data-checked:bg-primary',
        className,
    )}
    {...props}
>
    <RadioIndicatorPrimitive class="flex size-4 items-center justify-center">
        <span
            class="absolute top-1/2 start-1/2 size-2 -translate-x-1/2 rtl:translate-x-1/2 -translate-y-1/2 rounded-full bg-primary-foreground"
        ></span>
    </RadioIndicatorPrimitive>
</RadioPrimitive>
