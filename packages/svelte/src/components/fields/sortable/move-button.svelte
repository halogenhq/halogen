<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Button, type ButtonSize } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import { parts } from './parts';

    let {
        value,
        by,
        name,
        size = 'icon-sm',
        children: icon,
    }: { value: string; by: number; name: string; size?: ButtonSize; children: Snippet } = $props();
</script>

<NameTip {name}>
    {#snippet render({ props })}
        <parts.Move {...props} item={value} {by}>
            {#snippet render(move)}
                <Button
                    {...move.props}
                    type="button"
                    variant="ghost"
                    {size}
                    disabled={move.state.disabled}
                    focusableWhenDisabled
                >
                    {@render icon()}
                </Button>
            {/snippet}
        </parts.Move>
    {/snippet}
</NameTip>
