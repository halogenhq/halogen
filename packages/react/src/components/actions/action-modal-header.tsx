import { colorClass, type Action, type Translator } from '@halogenhq/core';
import { postRun } from '@halogenhq/core/action-run';
import type { ModalProps } from '@/components/actions/action-modal';
import { Icon } from '@/components/icon';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { toast } from '@/lib/toast';

// A small modal is centred, and any other keeps its header at the start and its buttons at the end.
export function alignmentOf(action: Action) {
    return action.modalWidth === 'sm'
        ? { header: 'items-center text-center', footer: 'justify-center' }
        : { header: '', footer: 'justify-end' };
}

// Inline in the heading's first line, so it travels with the text whether the header centres it or not.
export function ModalIcon({ action }: { action: Action }) {
    if (!action.modalIcon) return null;
    const color = action.modalIconColor ?? action.color;
    return (
        <Icon
            name={action.modalIcon}
            aria-hidden="true"
            className={cn(
                'me-2 inline size-5 align-text-bottom',
                color ? colorClass(color, 'text') : 'text-muted-foreground',
            )}
        />
    );
}

// The line that the record's own description takes once it arrives.
export function DescriptionSkeleton() {
    return <Skeleton aria-hidden="true" className="my-0.5 h-4 w-2/3" />;
}

// The page shows the outcome at once, so the modal closes as the run starts.
export function optimistically({ action, url, slug, options, loaded, onOpenChange }: ModalProps, t: Translator) {
    const { signal } = loaded;
    postRun(action, url, { slug, t, notify: toast }, options, { onSend: () => onOpenChange(false), signal });
}
