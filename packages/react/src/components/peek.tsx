import { isSafeUrl } from '@halogenhq/core';
import { PanelRightOpenIcon } from 'lucide-react';
import { useEffect, useRef, useState, type FocusEvent, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

const PeekCard = lazyExport(() => import('@/components/peek-card'), 'PeekCard');

// As long as a tooltip's delay, in milliseconds.
const DELAY = 600;

type Props = {
    // What answers the related record's entries, as the server gave it.
    url: string | null | undefined;
    // The column's or the entry's label.
    label: string;
    // Whether the value holds a control of its own, such as a link, so that a button after it opens the card.
    beside: boolean;
    className?: string;
    children: ReactNode;
};

// A card of the related record beside `children`, its value, which the pointer, the focus or a press opens.
export function Peek({ url, label, beside, className, children }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    // The focus that comes back to the trigger as its card closes opens no other.
    const rests = useRef(false);
    useEffect(() => () => clearTimeout(timer.current), []);
    if (!url || !isSafeUrl(url)) return children;

    const change = (next: boolean) => {
        clearTimeout(timer.current);
        rests.current = !next;
        setOpen(next);
    };
    const trigger = {
        onFocus: (event: FocusEvent<HTMLElement>) => {
            if (rests.current || !event.currentTarget.matches(':focus-visible')) return;
            timer.current = setTimeout(() => setOpen(true), DELAY);
        },
        onBlur: () => {
            clearTimeout(timer.current);
            rests.current = false;
        },
    };
    const name = t('peek.open', { label });
    return (
        <Popover open={open} onOpenChange={change} openOnHover delay={DELAY}>
            {beside ? (
                <span className="inline-flex max-w-full min-w-0 items-center gap-1">
                    {children}
                    <PopoverTrigger
                        aria-label={name}
                        render={
                            <Button variant="ghost" iconOnly size="xs" className="shrink-0 text-muted-foreground" />
                        }
                        {...trigger}
                    >
                        <PanelRightOpenIcon aria-hidden className="rtl:-scale-x-100" />
                    </PopoverTrigger>
                </span>
            ) : (
                <PopoverTrigger
                    // The line is the trigger's own, since a value's inner box takes no underline or cuts it. On a card, its
                    // hit area stays over that of a tooltip on the next line.
                    className={cn(
                        'relative hit-area min-h-6 pointer-coarse:z-1 w-fit max-w-full min-w-0 cursor-default rounded-sm text-start before:absolute before:inset-x-0 before:bottom-0.5 before:border-b before:border-dotted before:border-muted-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring',
                        className,
                    )}
                    {...trigger}
                >
                    {children}
                </PopoverTrigger>
            )}
            <PopoverContent
                aria-label={name}
                align="start"
                initialFocus="none"
                className="@container w-80 max-w-[calc(100vw-2rem)] p-4"
            >
                <Suspense fallback={<PeekLoading label={t('peek.loading')} />}>
                    <PeekCard url={url} loading={<PeekLoading label={t('peek.loading')} />} />
                </Suspense>
            </PopoverContent>
        </Popover>
    );
}

function PeekLoading({ label }: { label: string }) {
    return (
        <div role="status" aria-label={label} className="flex flex-col gap-2">
            <Skeleton className="h-4 w-1/4" />
            <Skeleton className="h-4 w-3/4" />
            <Skeleton className="h-4 w-1/2" />
        </div>
    );
}
