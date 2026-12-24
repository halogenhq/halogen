<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { onDestroy, type ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let {
        value,
        variant = 'ghost',
        size = 'icon-xs',
        class: className,
        onclick,
        ...props
    }: ComponentProps<typeof Button> & { value: string } = $props();

    let copied = $state(false);
    let timeout: ReturnType<typeof setTimeout> | undefined;

    function copy() {
        navigator.clipboard
            .writeText(value)
            .then(() => {
                copied = true;
                clearTimeout(timeout);
                timeout = setTimeout(() => (copied = false), 2000);
            })
            .catch(() => {});
    }

    onDestroy(() => clearTimeout(timeout));
</script>

<Button
    data-slot="code-block-copy-button"
    data-copied={copied || undefined}
    {variant}
    {size}
    aria-label={copied ? 'Copied' : 'Copy'}
    class={cn(className)}
    onclick={(event, details) => {
        onclick?.(event, details);
        copy();
    }}
    {...props}
>
    {#if copied}<CheckIcon />{:else}<CopyIcon />{/if}
</Button>
<span aria-live="polite" class="sr-only">{copied ? 'Copied' : ''}</span>
