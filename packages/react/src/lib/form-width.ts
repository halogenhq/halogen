import { MAX_WIDTHS, type Form } from '@halogenhq/core';
import { cn } from '@/lib/cn';

// The page's content width, which the form shares with the relation managers under it, or the `maxWidth` that the form
// sets, which then holds in place of the width that core's `pageCards` gives its cards.
export function formWidth(form: Form) {
    return cn('w-full min-w-0', form.maxWidth && ['[--form-width:none]', MAX_WIDTHS[form.maxWidth]]);
}
