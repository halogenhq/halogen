import { isBlankText } from '@halogenhq/core';
import { useId, useState, type FormEvent } from 'react';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { SubmitButton } from '@/components/submit-button';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

type Props = {
    title: string;
    // In characters.
    limit: number;
    // Whether the dialog closes, as it does once the new title is saved.
    onRename: (title: string) => Promise<boolean>;
    onClose: () => void;
    // What takes the focus as the dialog closes, where a menu that closed opened it.
    finalFocus?: () => HTMLElement | null | undefined;
};

export function RenameDialog({ title: current, limit, onRename, onClose, finalFocus }: Props) {
    const t = useTranslator();
    const id = useId();
    const [open, setOpen] = useState(true);
    const [title, setTitle] = useState(current);
    const [processing, setProcessing] = useState(false);

    const submit = async (event: FormEvent) => {
        event.preventDefault();
        if (isBlankText(title) || processing) return;
        setProcessing(true);
        const renamed = await onRename(title);
        setProcessing(false);
        if (renamed) setOpen(false);
    };

    return (
        <ResponsiveDialog
            open={open}
            onOpenChange={(next) => !processing && setOpen(next)}
            onOpenChangeComplete={(next) => !next && onClose()}
        >
            <ResponsiveDialogContent className="sm:max-w-md!" finalFocus={finalFocus}>
                <form onSubmit={(event) => void submit(event)} className="contents">
                    <DialogHeader>
                        <DialogTitle>{t('screens.rename')}</DialogTitle>
                    </DialogHeader>
                    <Field>
                        <FieldLabel htmlFor={`${id}-title`}>{t('screens.title_label')}</FieldLabel>
                        <Input
                            id={`${id}-title`}
                            value={title}
                            onValueChange={setTitle}
                            maxLength={limit}
                            required
                            autoComplete="off"
                        />
                    </Field>
                    <DialogFooter>
                        <Button type="button" variant="outline" disabled={processing} onClick={() => setOpen(false)}>
                            {t('actions.cancel')}
                        </Button>
                        <SubmitButton pending={processing} disabled={isBlankText(title)}>
                            {t('screens.rename')}
                        </SubmitButton>
                    </DialogFooter>
                </form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
