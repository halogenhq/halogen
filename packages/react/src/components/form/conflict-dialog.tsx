import {
    colorClass,
    type FieldConflict,
    type FormField,
    isObject,
    isRelatedRecord,
    shownFields,
    type Translator,
} from '@halogenhq/core';
import { codeName } from '@halogenhq/core/codes';
import type { FormDataConvertible } from '@inertiajs/core';
import { useState } from 'react';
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
import { Field, FieldContent, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useLanguage, useTranslator } from '@/lib/i18n';

type Props = {
    conflicts: FieldConflict[];
    // Takes their values of the fields that `theirs` names, and this form's of the others.
    onResolve: (theirs: string[]) => void;
    // Keeps this form's values, without saving.
    onDismiss: () => void;
    // Choosing saves the form after a save that another overtook, and otherwise only applies the choice.
    saves?: boolean;
};

type Choice = 'mine' | 'theirs';

// Render it only while there are conflicts, so that each set of them starts with this form's values chosen.
export function ConflictDialog({ conflicts, onResolve, onDismiss, saves = true }: Props) {
    const t = useTranslator();
    const language = useLanguage();
    const [choices, setChoices] = useState<Record<string, Choice>>({});
    const choice = (name: string) => choices[name] ?? 'mine';

    return (
        // The body holds it, since the form that renders it would hold its radios and submit on Enter in one.
        <AlertDialog
            open
            container={body}
            onOpenChange={(open) => {
                if (!open) onDismiss();
            }}
        >
            <AlertDialogContent data-halogen-modal="" className="modal">
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('forms.conflict.heading')}</AlertDialogTitle>
                    <AlertDialogDescription>{t('forms.conflict.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                {conflicts.map(({ field, mine, theirs }) => (
                    <FieldSet key={field.name}>
                        <FieldLegend variant="label">{field.label}</FieldLegend>
                        <RadioGroup
                            name={`conflict-${field.name}`}
                            value={choice(field.name)}
                            onValueChange={(next) =>
                                setChoices((current) => ({ ...current, [field.name]: next as Choice }))
                            }
                        >
                            {(
                                [
                                    ['mine', t('forms.conflict.mine'), mine],
                                    ['theirs', t('forms.conflict.theirs'), theirs],
                                ] as const
                            ).map(([value, label, shown]) => {
                                const id = `conflict-${field.name}-${value}`;
                                return (
                                    <Field key={value} orientation="horizontal">
                                        <RadioGroupItem id={id} value={value} />
                                        <FieldContent>
                                            <FieldLabel htmlFor={id} className="font-normal">
                                                {label}
                                            </FieldLabel>
                                            <p className="line-clamp-3 text-sm break-words text-muted-foreground">
                                                {display(field, shown, language, t)}
                                            </p>
                                        </FieldContent>
                                    </Field>
                                );
                            })}
                        </RadioGroup>
                    </FieldSet>
                ))}
                <AlertDialogFooter>
                    <AlertDialogCancel className={cn('h-control', controlSurface)}>
                        {t('forms.conflict.keep_editing')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        className={cn('h-control', colorClass('primary', 'solid'))}
                        onClick={() =>
                            onResolve(
                                conflicts.map(({ field }) => field.name).filter((name) => choice(name) === 'theirs'),
                            )
                        }
                    >
                        {t(saves ? 'actions.save' : 'realtime.apply')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

function display(field: FormField, value: FormDataConvertible, language: string, t: Translator): string {
    if (value === null || value === undefined || value === '' || (Array.isArray(value) && value.length === 0)) {
        return t('values.empty');
    }
    if (typeof value === 'boolean') return t(value ? 'values.true' : 'values.false');
    if (isRelatedRecord(field) && isObject(value)) {
        return shownFields(field.children)
            .filter((own) => value[own.name] !== undefined)
            .map((own) => `${own.label}: ${display(own, value[own.name] as FormDataConvertible, language, t)}`)
            .join(', ');
    }
    const options = 'options' in field ? (field.options ?? []) : [];
    const source = 'optionsSource' in field ? field.optionsSource : undefined;
    const label = (value: unknown) =>
        options.find((option) => option.value === String(value))?.label ??
        (source ? codeName(source.kind, String(value), language, source.codes) : String(value));
    if (Array.isArray(value)) return value.map(label).join(', ');
    if (typeof value === 'object') return JSON.stringify(value);
    return label(value);
}
