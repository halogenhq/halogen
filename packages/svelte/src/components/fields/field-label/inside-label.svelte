<script lang="ts">
    import { FieldLabel } from '@/components/ui/field';
    import { InputGroupAddon } from '@/components/ui/input-group';

    // The label at the start of an input group, tied to its input.
    let { label, id }: { label: string; id: string } = $props();
</script>

<InputGroupAddon align="inline-start">
    <FieldLabel for={id} class="text-foreground" data-field-control={id}>{label}</FieldLabel>
</InputGroupAddon>
