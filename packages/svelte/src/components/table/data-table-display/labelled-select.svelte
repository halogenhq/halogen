<script lang="ts">
    import { Label } from '@/components/ui/label';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

    let {
        label,
        items,
        value = $bindable(),
    }: {
        label: string;
        items: { value: string; label: string }[];
        value: string;
    } = $props();

    const id = $props.id();
</script>

<div class="flex flex-col gap-2">
    <Label for={id}>{label}</Label>
    <Select {items} bind:value={() => value, (next) => (value = next ?? '')}>
        <SelectTrigger class="w-full" {id}><SelectValue /></SelectTrigger>
        <SelectContent>
            <SelectGroup>
                {#each items as item (item.value)}
                    <SelectItem value={item.value}>{item.label}</SelectItem>
                {/each}
            </SelectGroup>
        </SelectContent>
    </Select>
</div>
