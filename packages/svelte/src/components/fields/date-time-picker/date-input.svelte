<script lang="ts">
    import { DatePickerHint, DatePickerInput } from '@ui-sdk/svelte/date-picker';
    import type { ComponentProps } from 'svelte';
    import GroupControl from '@/components/fields/group-control.svelte';

    // Shows the locale's format while it is empty, and describes the input with it.
    let {
        describedBy,
        ...input
    }: Omit<ComponentProps<typeof DatePickerInput>, 'placeholder' | 'render'> & { describedBy?: string } = $props();
</script>

<DatePickerHint>
    {#snippet render({ props: hint, state })}
        <span {...hint} class="sr-only">{state.placeholder}</span>
        <DatePickerInput {...input} placeholder={state.placeholder}>
            <!-- The picker describes its input with the hint alone. -->
            {#snippet render({ props })}
                <GroupControl {...props} aria-describedby={[describedBy, hint.id].filter(Boolean).join(' ')} />
            {/snippet}
        </DatePickerInput>
    {/snippet}
</DatePickerHint>
