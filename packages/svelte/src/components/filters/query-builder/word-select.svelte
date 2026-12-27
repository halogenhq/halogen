<script lang="ts">
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

    // The choice of a rule's constraint, of its operator or of a named range of days.
    let {
        label,
        items,
        value,
        onChange,
    }: {
        label: string;
        items: { value: string; label: string }[];
        value: string | null;
        onChange: (value: string | null) => void;
    } = $props();
</script>

<Select {items} {value} onValueChange={onChange}>
    <SelectTrigger class="min-w-32 flex-1" aria-label={label}><SelectValue placeholder={label} /></SelectTrigger>
    <SelectContent>
        <SelectGroup>
            {#each items as item (item.value)}
                <SelectItem value={item.value}>{item.label}</SelectItem>
            {/each}
        </SelectGroup>
    </SelectContent>
</Select>
