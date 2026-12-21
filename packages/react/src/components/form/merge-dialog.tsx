import { colorClass } from '@halogenhq/core';
import { type ReactNode, useState } from 'react';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { controlSurface } from '@/components/fields/control-state';
import { Field, FieldContent, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';

export type MergeField = {
    name: string;
    label: string;
    current: ReactNode;
    other: ReactNode;
    error?: string;
};

export type Side = 'current' | 'other';

type Props = {
    // Names the radios, so that two dialogs never share one.
    id: string;
    heading: string;
    description: string;
    fields: MergeField[];
    // What choosing each side reads, as "Keep mine" and "Take theirs".
    sides: Record<Side, string>;
    initial: Side;
    confirm: string;
    cancel: string;
    busy?: boolean;
    // The fields whose other value the user chose.
    onConfirm: (others: string[]) => void;
    onDismiss: () => void;
};

// Two values of each field, one to keep. Render it only while it has fields, so that each set starts at `initial`.
export function MergeDialog(props: Props) {
    const { id, fields, sides, initial, busy = false } = props;
    const [choices, setChoices] = useState<Record<string, Side>>({});
    const choice = (name: string) => choices[name] ?? initial;

    return (
        // The body holds it, since a form that renders it would hold its radios and submit on Enter in one.
        <AlertDialog
            open
            container={body}
            onOpenChange={(open) => {
                if (!open) props.onDismiss();
            }}
        >
            <AlertDialogContent data-halogen-modal="" className="modal">
                <AlertDialogHeader>
                    <AlertDialogTitle>{props.heading}</AlertDialogTitle>
                    <AlertDialogDescription>{props.description}</AlertDialogDescription>
                </AlertDialogHeader>
                {fields.map((field) => (
                    <FieldSet key={field.name} data-invalid={field.error ? true : undefined}>
                        <FieldLegend variant="label">{field.label}</FieldLegend>
                        <RadioGroup
                            name={`${id}-${field.name}`}
                            value={choice(field.name)}
                            onValueChange={(next) =>
                                setChoices((current) => ({
                                    ...current,
                                    [field.name]: next as Side,
                                }))
                            }
                        >
                            {(['current', 'other'] as const).map((side) => {
                                const radio = `${id}-${field.name}-${side}`;
                                return (
                                    <Field key={side} orientation="horizontal">
                                        <RadioGroupItem id={radio} value={side} />
                                        <FieldContent>
                                            <FieldLabel htmlFor={radio} className="font-normal">
                                                {sides[side]}
                                            </FieldLabel>
                                            <div className="line-clamp-3 text-sm break-words text-muted-foreground">
                                                {field[side]}
                                            </div>
                                        </FieldContent>
                                    </Field>
                                );
                            })}
                        </RadioGroup>
                        {field.error && <FieldError>{field.error}</FieldError>}
                    </FieldSet>
                ))}
                <AlertDialogFooter>
                    <AlertDialogCancel className={cn('h-control', controlSurface)}>{props.cancel}</AlertDialogCancel>
                    <AlertDialogAction
                        className={cn('h-control', colorClass('primary', 'solid'))}
                        disabled={busy}
                        onClick={(event) => {
                            // The dialog closes once the write that the choice starts has answered.
                            if (busy) event.preventDefault();
                            props.onConfirm(fields.map(({ name }) => name).filter((name) => choice(name) === 'other'));
                        }}
                    >
                        {props.confirm}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
