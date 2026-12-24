<script lang="ts">
    import { OTPInputGroup as OTPInputGroupPrimitive } from '@ui-sdk/svelte/otp-input';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof OTPInputGroupPrimitive> = $props();
</script>

<OTPInputGroupPrimitive
    class={cn(
        'flex items-center rounded-lg has-aria-invalid:border-destructive has-aria-invalid:ring-3 has-aria-invalid:ring-destructive/20 dark:has-aria-invalid:ring-destructive/40',
        className,
    )}
    {...props}
/>
