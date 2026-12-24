<script lang="ts">
    import { ComboboxInput } from '@/components/ui/combobox';

    // The search at the top of a combobox's popup. A sheet moves the input alone into its header.
    let {
        label,
        placeholder,
        autofocus = true,
    }: { label: string; placeholder: string; autofocus?: boolean } = $props();
</script>

<ComboboxInput
    {autofocus}
    showTrigger={false}
    aria-label={label}
    {placeholder}
    class="group-data-[presentation=sheet]/combobox-content:hidden"
/>
