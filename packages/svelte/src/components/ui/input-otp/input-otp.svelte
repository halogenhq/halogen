<script lang="ts">
    import { OTPInput as OTPInputPrimitive } from '@ui-sdk/svelte/otp-input';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        containerClass,
        value = $bindable(),
        ...props
    }: ComponentProps<typeof OTPInputPrimitive> & {
        containerClass?: string;
    } = $props();
</script>

<OTPInputPrimitive
    class={cn(
        'flex items-center gap-2 has-disabled:opacity-50 data-disabled:cursor-not-allowed data-disabled:opacity-50',
        containerClass,
        className,
    )}
    bind:value
    {...props}
/>
