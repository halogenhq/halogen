<script lang="ts">
    import type { FilterOf } from '@halogenhq/core/filters';
    import type { FilterProps } from '@/components/filters/filter-select';
    import { Checkbox } from '@/components/ui/checkbox';
    import { Label } from '@/components/ui/label';
    import { Switch } from '@/components/ui/switch';

    // At the height of the controls it lines up with.
    let { filter, value, onChange }: FilterProps<FilterOf<'QueryFilter'>> = $props();

    const id = $props.id();
    const on = $derived(value === '1' || value === 'true');
    const change = (checked: boolean | 'indeterminate') => onChange(checked === true ? '1' : undefined);
</script>

<div class="choice-row flex h-8 items-center gap-2">
    {#if filter.toggle === true}
        <Switch {id} checked={on} onCheckedChange={change} />
    {:else}
        <Checkbox {id} checked={on} onCheckedChange={change} />
    {/if}
    <Label for={id}>{filter.label}</Label>
</div>
