import { colorClass, type Discussion } from '@halogenhq/core';
import { fetchThread, lastSeenKey, readLastSeen } from '@halogenhq/core/discussions';
import { usePage } from '@inertiajs/react';
import { MessageCircleIcon } from 'lucide-react';
import { lazy, useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const DiscussionSheet = lazy(() =>
    import('@/components/discussions/discussion-sheet').then((module) => ({ default: module.DiscussionSheet })),
);

/**
 * The Discussion button of a page's header, with how many of the others' messages the user hasn't seen, which opens
 * the discussion's sheet beside the page. The count starts after the newest message that the user saw in this browser,
 * and the server counts it only once the discussion's newest message is one the user hasn't seen. Below `sm` it keeps
 * its icon and its count alone, named by its label, so that the page's own actions keep their room on a phone.
 */
export function DiscussionButton({ discussion }: { discussion: Discussion }) {
    const t = useTranslator();
    const { props } = usePage();
    const seenKey = lastSeenKey(props, discussion.url);
    const [open, setOpen] = useState(false);
    const [unread, setUnread] = useState(0);

    useEffect(() => {
        if (open) return;
        const seen = readLastSeen(seenKey);
        if (!discussion.latest || discussion.latest === seen) {
            setUnread(0);
            return;
        }
        const controller = new AbortController();
        fetchThread(discussion.url, { seen }, controller.signal).then(
            (thread) => setUnread(thread.unread),
            () => {},
        );
        return () => controller.abort();
    }, [discussion.url, discussion.latest, open, seenKey]);

    return (
        <>
            <Button
                variant="outline"
                // The header's controls share the density's control height, and a phone's icon alone is as wide.
                className={cn('h-control max-sm:min-w-control', controlSurface)}
                aria-haspopup="dialog"
                aria-expanded={open}
                aria-label={unread > 0 ? t('discussions.button_unread', { count: unread }) : undefined}
                onClick={() => setOpen(true)}
            >
                <MessageCircleIcon aria-hidden />
                <span className="max-sm:sr-only">{t('discussions.button')}</span>
                {unread > 0 && (
                    <span aria-hidden className={cn('status-badge', colorClass('gray', 'subtle'))}>
                        {unread}
                    </span>
                )}
            </Button>
            {open && (
                <Suspense fallback={null}>
                    <DiscussionSheet
                        discussion={discussion}
                        seenKey={seenKey}
                        onClose={() => {
                            setOpen(false);
                            setUnread(0);
                        }}
                    />
                </Suspense>
            )}
        </>
    );
}
