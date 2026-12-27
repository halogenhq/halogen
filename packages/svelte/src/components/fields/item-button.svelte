<script lang="ts">
    import { tick, type ComponentProps, type Snippet } from 'svelte';
    import { Button, type ButtonSize } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';

    // A button of a list's item, which another part's trigger may draw. One that moves the item keeps the focus, and so
    // does one that can't move it further, which a disabled one would drop.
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

    async function press(...click: Parameters<NonNullable<typeof onclick>>) {
        const button = click[0].currentTarget as HTMLElement;
        onclick?.(...click);
        await tick();
        if (document.activeElement === document.body) button.focus();
    }
</script>

<NameTip {...trigger} name={label}>
    {#snippet render({ props })}
        <Button {...props} type="button" variant="ghost" {size} {disabled} onclick={press} focusableWhenDisabled>
            {@render icon()}
        </Button>
    {/snippet}
</NameTip>
