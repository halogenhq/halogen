<script lang="ts">
    import type { DateTimePicker, FieldProps } from '@halogenhq/core';
    import DesignedPicker from './designed-picker.svelte';
    import NativePicker from './native-picker.svelte';

    // The store keeps the record's own value until the user changes it, so saving another field keeps its precision.
    let props: FieldProps<DateTimePicker> = $props();
</script>

{#if props.component.native}<NativePicker {...props} />{:else}<DesignedPicker {...props} />{/if}
