import type { RevealedValue } from '@halogenhq/core';
import { CopyIcon } from 'lucide-react';
import { useId } from 'react';
import { Button } from '@/components/patterns/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

// What a dialog shows of values that the server never shows again, each with a button that copies it.
export function CopyOnce({
    title,
    description,
    values,
    onDone,
}: {
    title: string;
    description: string;
    values: RevealedValue[];
    onDone: () => void;
}) {
    const t = useTranslator();
    const id = useId();
    return (
        <>
            <DialogHeader>
                <DialogTitle>{title}</DialogTitle>
                <DialogDescription>{description}</DialogDescription>
            </DialogHeader>
            <FieldGroup>
                {values.map(({ label, value }, index) => (
                    <Field key={index}>
                        <FieldLabel htmlFor={`${id}-${index}`}>{label}</FieldLabel>
                        <div className="flex gap-2">
                            <Input id={`${id}-${index}`} value={value} readOnly className="font-mono" />
                            <Button
                                variant="outline"
                                size="icon"
                                aria-label={t('table.copy', { label })}
                                onClick={() => void copyText(value, t)}
                            >
                                <CopyIcon aria-hidden />
                            </Button>
                        </div>
                    </Field>
                ))}
            </FieldGroup>
            <DialogFooter>
                <Button onClick={onDone}>{t('ai.tokens.done')}</Button>
            </DialogFooter>
        </>
    );
}
