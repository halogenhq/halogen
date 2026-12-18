import { colorClass, type Discussion } from '@halogenhq/core';
import { fetchThread, lastSeenKey, readLastSeen } from '@halogenhq/core/discussions';
import { usePage } from '@inertiajs/react';
import { MessageCircleIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useSidePanel } from '@/components/patterns/side-panel';
import { controlSurface } from '@/components/fields/control-state';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

const DiscussionSheet = lazyExport(() => import('@/components/discussions/discussion-sheet'), 'DiscussionSheet');

// The count starts after the newest message that the user saw in this browser, and the server counts it only once the
// discussion's newest message is one the user hasn't seen. Below `sm` the button keeps its icon and its count alone, so
// that the page's own actions keep their room on a phone.
export function DiscussionButton({ discussion }: { discussion: Discussion }) {
    const t = useTranslator();
    const { props } = usePage();
    const seenKey = lastSeenKey(props, discussion.url);
    const side = useSidePanel('discussion', {
        title: t('discussions.title'),
        description: t('discussions.description'),
    });
    const open = side.isOpen;
    const [unread, setUnread] = useState(0);

    useEffect(() => {
        if (open) {
            setUnread(0);
            return;
        }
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
                aria-expanded={open}
                aria-label={unread > 0 ? t('discussions.button_unread', { count: unread }) : undefined}
                onClick={side.open}
            >
                <MessageCircleIcon aria-hidden />
                <span className="max-sm:sr-only">{t('discussions.button')}</span>
                {unread > 0 && (
                    <span aria-hidden className={cn('status-badge', colorClass('gray', 'subtle'))}>
                        {unread}
                    </span>
                )}
            </Button>
            {side.portal(
                <Suspense fallback={null}>
                    <DiscussionSheet discussion={discussion} seenKey={seenKey} />
                </Suspense>,
            )}
        </>
    );
}
