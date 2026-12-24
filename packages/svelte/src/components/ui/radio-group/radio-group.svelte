<script lang="ts">
    import { RadioGroup as RadioGroupPrimitive } from '@ui-sdk/svelte/radio';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, value = $bindable(), ...props }: ComponentProps<typeof RadioGroupPrimitive> = $props();
</script>

<RadioGroupPrimitive class={cn('grid w-full gap-2', className)} bind:value {...props} />
