import type { ScreenView as View, ScreensShowProps } from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { ScreenView } from '@/components/screens/screen-view';
import { Button } from '@/components/patterns/button';
import { useHeldSidePanel } from '@/components/patterns/side-panel';
import {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toastErrors } from '@/lib/writes';

type Props = {
    view: View;
    conversation: string;
    toolCall: string;
};

// A screen in the conversation, at the conversation's width, which **Open as a page** gives the whole page. Saving names
// the call, whose screen the server reads, and opens the saved one, behind a panel that lies over the page. While the
// page beside the panel shows it, opened or saved, the answer keeps its title alone. On the page of a screen that the
// user saved, **Replace** gives it this one's parts.
export function ScreenOutput({ view, conversation, toolCall }: Props) {
    const t = useTranslator();
    const { assistant, sidebar } = usePanel();
    const { hold, release } = useHeldSidePanel();
    const overPage = useIsBelow(sidebar?.breakpoint ?? 'lg');
    const page = usePage<Partial<ScreensShowProps>>();
    const screensUrl = assistant?.screensUrl;
    const onScreen = page.component === 'Halogen/Screens/Show';
    const replaces = onScreen && page.props.saved?.isOwn ? page.props.saved : undefined;
    const [state, setState] = useState<'idle' | 'busy' | 'saved' | 'replaced'>('idle');
    const [savedUrl, setSavedUrl] = useState<string>();
    const source = { conversationId: conversation, toolCallId: toolCall };
    const shown =
        !overPage &&
        onScreen &&
        ((page.props.source?.conversationId === conversation && page.props.source.toolCallId === toolCall) ||
            page.url === savedUrl);

    const writing = (done: 'saved' | 'replaced') => ({
        onStart: () => {
            hold();
            setState('busy');
        },
        onSuccess: (next: { url: string }) => {
            setState(done);
            if (done === 'saved') setSavedUrl(next.url);
        },
        onError: toastErrors,
        onFinish: () => {
            release();
            setState((now) => (now === 'busy' ? 'idle' : now));
        },
    });

    if (shown) {
        return (
            <section aria-label={view.title}>
                <Card size="sm">
                    <CardHeader>
                        <CardTitle>
                            <h4>{view.title}</h4>
                        </CardTitle>
                    </CardHeader>
                </Card>
            </section>
        );
    }

    return (
        <section aria-label={view.title}>
            <Card size="sm" className="gap-0 py-0">
                <CardHeader className="items-center border-b py-2">
                    <CardTitle>
                        <h4>{view.title}</h4>
                    </CardTitle>
                    {view.url && (
                        <CardAction className="-me-1.5 self-center">
                            <Button variant="ghost" size="sm" render={<Link href={view.url} />}>
                                {t('assistant.screen.open')}
                            </Button>
                        </CardAction>
                    )}
                    {view.description && <CardDescription>{view.description}</CardDescription>}
                </CardHeader>
                <CardContent className="min-w-0 px-0">
                    <ScreenView view={view} place="answer" />
                </CardContent>
                {screensUrl && (
                    <CardFooter className="flex-wrap gap-2">
                        <Button
                            variant="outline"
                            size="sm"
                            disabled={state !== 'idle'}
                            aria-busy={state === 'busy' || undefined}
                            onClick={() => router.post(screensUrl, { source }, writing('saved'))}
                        >
                            {t(state === 'saved' ? 'screens.saved' : 'screens.save')}
                        </Button>

                        {replaces && (
                            <Button
                                variant="outline"
                                size="sm"
                                disabled={state !== 'idle'}
                                onClick={() =>
                                    router.patch(
                                        replaces.url,
                                        { source },
                                        { ...writing('replaced'), preserveScroll: true },
                                    )
                                }
                            >
                                {t('screens.replace', { title: replaces.title })}
                            </Button>
                        )}
                    </CardFooter>
                )}
            </Card>
        </section>
    );
}
