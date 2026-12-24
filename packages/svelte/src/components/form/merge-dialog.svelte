<script module lang="ts">
    export type MergeField = {
        name: string;
        label: string;
        current: string;
        other: string;
        error?: string;
    };

    export type Side = 'current' | 'other';

    const SIDES: Side[] = ['current', 'other'];
</script>

<script lang="ts">
    import type { Snippet } from 'svelte';
    import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
    import {
        AlertDialog,
        AlertDialogDescription,
        AlertDialogFooter,
        AlertDialogHeader,
        AlertDialogTitle,
    } from '@/components/ui/alert-dialog';
    import { Field, FieldContent, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
    import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
    import { body } from '@/lib/body';

    // Two values of each field, one to keep. Render it only while it has fields, so that each set starts at `initial`.
    let {
        id,
        heading,
        description,
        fields,
        sides,
        initial,
        confirm,
        cancel,
        busy = false,
        value,
        onConfirm,
        onDismiss,
    }: {
        // Names the radios, so that two dialogs never share one.
        id: string;
        heading: string;
        description: string;
        fields: MergeField[];
        // What choosing each side reads, as "Keep mine" and "Use theirs".
        sides: Record<Side, string>;
        initial: Side;
        confirm: string;
        cancel: string;
        busy?: boolean;
        // Draws a side's value otherwise than as its text.
        value?: Snippet<[field: MergeField, side: Side]>;
        // Takes the fields whose other value the user chose.
        onConfirm: (others: string[]) => void;
        onDismiss: () => void;
    } = $props();

    let choices = $state.raw<Record<string, Side>>({});
    const choice = (name: string) => choices[name] ?? initial;

    function confirmed(event: Event) {
        // The dialog closes once the write that the choice starts has answered.
        if (busy) event.preventDefault();
        onConfirm(fields.map(({ name }) => name).filter((name) => choice(name) === 'other'));
    }
</script>

<!-- The body holds it, since a form that renders it would hold its radios and submit on Enter in one. -->
<AlertDialog bind:open={() => true, (open) => open || onDismiss()} container={body}>
    <AlertDialogContent>
        <AlertDialogHeader>
            <AlertDialogTitle>{heading}</AlertDialogTitle>
            <AlertDialogDescription>{description}</AlertDialogDescription>
        </AlertDialogHeader>
        {#each fields as field (field.name)}
            <FieldSet data-invalid={field.error ? true : undefined}>
                <FieldLegend variant="label">{field.label}</FieldLegend>
                <RadioGroup
                    name={`${id}-${field.name}`}
                    bind:value={
                        () => choice(field.name), (next) => (choices = { ...choices, [field.name]: next as Side })
                    }
                >
                    {#each SIDES as side (side)}
                        <Field orientation="horizontal">
                            <RadioGroupItem id={`${id}-${field.name}-${side}`} value={side} />
                            <FieldContent>
                                <FieldLabel for={`${id}-${field.name}-${side}`} class="font-normal">
                                    {sides[side]}
                                </FieldLabel>
                                <div class="line-clamp-3 text-sm break-words text-muted-foreground">
                                    {#if value}{@render value(field, side)}{:else}{field[side]}{/if}
                                </div>
                            </FieldContent>
                        </Field>
                    {/each}
                </RadioGroup>
                {#if field.error}<FieldError>{field.error}</FieldError>{/if}
            </FieldSet>
        {/each}
        <AlertDialogFooter>
            <AlertDialogCancel>{cancel}</AlertDialogCancel>
            <AlertDialogAction disabled={busy} onclick={confirmed}>{confirm}</AlertDialogAction>
        </AlertDialogFooter>
    </AlertDialogContent>
</AlertDialog>
