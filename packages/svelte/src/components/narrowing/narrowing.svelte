<script lang="ts">
    import { Checkbox } from '@/components/ui/checkbox';
    import { Field, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
    import { RadioGroup } from '@/components/ui/radio-group';
    import { cn } from '@/lib/cn';
    import RadioChoice from './radio-choice.svelte';
    import { toggled } from './toggled';

    // What a credential covers: all of it, or those that the user picks.
    let {
        id,
        legend,
        all,
        some,
        options,
        chosen = $bindable(),
        disabled,
        error,
        class: className,
    }: {
        id: string;
        legend: string;
        all: string;
        some: string;
        options: { value: string; label: string }[];
        // `null` for all of them.
        chosen: string[] | null;
        disabled?: boolean;
        error?: string;
        class?: string;
    } = $props();
</script>

<FieldSet data-invalid={!!error} class="pointer-coarse:has-[>[data-slot=radio-group]]:gap-6">
    <FieldLegend variant="label" {id}>{legend}</FieldLegend>
    <RadioGroup
        bind:value={() => (chosen ? 'chosen' : 'all'), (value) => (chosen = value === 'chosen' ? [] : null)}
        aria-labelledby={id}
        {disabled}
        class="pointer-coarse:gap-6"
    >
        <RadioChoice id={`${id}-all`} value="all" label={all} />
        <RadioChoice id={`${id}-chosen`} value="chosen" label={some} />
    </RadioGroup>
    {#if chosen}
        <div
            class={cn('flex flex-col gap-2 ps-6 pointer-coarse:gap-6', className)}
            role="group"
            aria-labelledby={`${id}-chosen`}
        >
            {#each options as option (option.value)}
                <Field orientation="horizontal">
                    <Checkbox
                        id={`${id}-option-${option.value}`}
                        bind:checked={
                            () => chosen?.includes(option.value) ?? false,
                            (on) => (chosen = toggled(chosen ?? [], option.value, on === true))
                        }
                        {disabled}
                    />
                    <FieldLabel for={`${id}-option-${option.value}`} class="font-normal">{option.label}</FieldLabel>
                </Field>
            {/each}
        </div>
    {/if}
    {#if error}<FieldError>{error}</FieldError>{/if}
</FieldSet>
