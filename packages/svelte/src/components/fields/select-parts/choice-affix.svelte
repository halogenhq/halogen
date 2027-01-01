<script lang="ts">
    import { hasSuffix, hasPrefix, type SelectChoice } from '@halogenhq/core/choices';
    import Icon from '@/components/icon.svelte';
    import { InputGroupText } from '@/components/ui/input-group';

    // Inside the control's box, as a text input's are. They aren't part of the select's value.
    let { choice, side }: { choice: SelectChoice; side: 'prefix' | 'suffix' } = $props();
    const icon = $derived(side === 'prefix' ? choice.affixes?.prefixIcon : choice.affixes?.suffixIcon);
</script>

{#if side === 'prefix' ? hasPrefix(choice) : hasSuffix(choice)}
    <InputGroupText class="shrink-0">
        {#if side === 'prefix' && choice.affixes?.prefix}<bdi>{choice.affixes.prefix}</bdi>{/if}
        {#if icon}<Icon name={icon} aria-hidden="true" />{/if}
        {#if side === 'suffix' && choice.affixes?.suffix}<bdi>{choice.affixes.suffix}</bdi>{/if}
    </InputGroupText>
{/if}
