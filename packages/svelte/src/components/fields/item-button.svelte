<script lang="ts">
    import type { ComponentProps, Snippet } from 'svelte';
    import { Button, type ButtonSize } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';

    // A button of a list's item, which another part's trigger may draw. One that can't move the item further keeps the
    // focus, which a disabled one would drop.
    let {
        label,
        size = 'icon-sm',
        disabled,
        onclick,
        children: icon,
        ...trigger
    }: Omit<ComponentProps<typeof NameTip>, 'name' | 'render' | 'children' | 'onclick'> & {
        label: string;
        size?: ButtonSize;
        disabled?: boolean;
        // The button's own, which it ignores once disabled.
        onclick?: ComponentProps<typeof Button>['onclick'];
        children: Snippet;
    } = $props();
</script>

<NameTip {...trigger} name={label}>
    {#snippet render({ props })}
        <Button {...props} type="button" variant="ghost" {size} {disabled} {onclick} focusableWhenDisabled>
            {@render icon()}
        </Button>
    {/snippet}
</NameTip>
