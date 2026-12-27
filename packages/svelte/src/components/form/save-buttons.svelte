<script lang="ts">
    import type { SaveButton } from '@halogenhq/core';
    import { Button, type ButtonSize } from '@/components/patterns/button';

    let {
        buttons,
        size,
        sent,
        disabled,
        onPress,
    }: {
        buttons: SaveButton[];
        size?: ButtonSize;
        // The button whose save runs.
        sent?: string;
        disabled: boolean;
        onPress: (button: SaveButton, element: HTMLElement) => void;
    } = $props();
</script>

<!-- None submits the form, so that Enter stays with the form's own save. -->
{#each buttons as button (button.name)}
    <Button
        type="button"
        variant="outline"
        {size}
        pending={sent === button.name}
        {disabled}
        onclick={(event: MouseEvent) => onPress(button, event.currentTarget as HTMLElement)}
    >
        {button.label}
    </Button>
{/each}
