import { MAX_WIDTHS, type Form } from '@halogenhq/core';
import { cn } from '@/lib/cn';

// The page's content width, which the form shares with the relation managers under it, or the narrower `maxWidth` that
// the form sets.
export function formWidth(form: Form) {
    return cn('w-full min-w-0', form.maxWidth && MAX_WIDTHS[form.maxWidth]);
}
