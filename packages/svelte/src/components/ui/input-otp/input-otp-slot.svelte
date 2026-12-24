<script lang="ts">
    import { OTPInputSlot } from '@ui-sdk/svelte/otp-input';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    type Props = ComponentProps<typeof OTPInputSlot>;

    let { class: className, render, ...props }: Props = $props();
</script>

{#snippet cell({ props, state }: Parameters<NonNullable<Props['render']>>[0])}
    <div {...props} data-active={state.active ? 'true' : undefined}>
        {state.char}
        {#if state.hasFakeCaret}
            <div class="pointer-events-none absolute inset-0 flex items-center justify-center">
                <div class="h-4 w-px animate-caret-blink bg-foreground duration-1000"></div>
            </div>
        {/if}
    </div>
{/snippet}

<OTPInputSlot
    render={render ?? cell}
    class={cn(
        'relative flex size-8 items-center justify-center border-y border-e border-input text-sm transition-all outline-none first:rounded-s-lg first:border-s last:rounded-e-lg aria-invalid:border-destructive data-[active=true]:z-10 data-[active=true]:border-ring data-[active=true]:ring-3 data-[active=true]:ring-ring/50 data-[active=true]:aria-invalid:border-destructive data-[active=true]:aria-invalid:ring-destructive/20 dark:bg-input/30 dark:data-[active=true]:aria-invalid:ring-destructive/40',
        className,
    )}
    {...props}
/>
