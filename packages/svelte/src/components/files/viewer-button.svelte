<script lang="ts">
    import type { Component } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';

    // Disabled for assistive technology alone, so that the focus stays on it.
    let {
        icon: Icon,
        label,
        flips,
        disabled,
        onPress,
    }: { icon: Component<any>; label: string; flips?: boolean; disabled?: boolean; onPress: () => void } = $props();
</script>

<Button
    variant="outline"
    size="icon-sm"
    class="aria-disabled:opacity-50"
    aria-label={label}
    aria-disabled={disabled || undefined}
    onclick={() => disabled || onPress()}
>
    <Icon aria-hidden="true" class={cn(flips && 'rtl:-scale-x-100')} />
</Button>
