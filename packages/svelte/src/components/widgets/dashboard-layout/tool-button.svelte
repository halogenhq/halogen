<script lang="ts">
    import { Button, type ButtonProps } from '@/components/patterns/button';

    // The icon alone beside a phone's title.
    let { name, children: icon, ...props }: ButtonProps & { name: string } = $props();
</script>

<Button class="aria-disabled:opacity-50 max-sm:aspect-square max-sm:px-0" focusableWhenDisabled {...props}>
    {#snippet children(state)}{@render icon?.(state)}<span class="max-sm:sr-only">{name}</span>{/snippet}
</Button>
