<script lang="ts">
    import { Field, FieldLabel } from '@/components/ui/field';
    import { RadioGroupItem } from '@/components/ui/radio-group';

    let { id, value, label }: { id: string; value: string; label: string } = $props();
</script>

<Field orientation="horizontal" class="w-auto">
    <RadioGroupItem {id} {value} />
    <FieldLabel for={id} class="font-normal">{label}</FieldLabel>
</Field>
