import type { ScreenView as View, ScreensShowProps } from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { LayoutDashboardIcon } from 'lucide-react';
import { useState } from 'react';
import { ScreenView } from '@/components/screens/screen-view';
import { Button } from '@/components/patterns/button';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemFooter,
    ItemMedia,
    ItemTitle,
} from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toastErrors } from '@/lib/writes';

type Props = {
    view: View;
    conversation: string;
    toolCall: string;
};

// A screen in the conversation, at the conversation's width, which **Open as a page** gives the whole page. Saving names
// the call, whose screen the server reads, and opens the saved one. While the page shows it, opened or saved, the answer
// keeps its title alone. On the page of a screen that the user saved, **Replace** gives it this one's parts.
export function ScreenOutput({ view, conversation, toolCall }: Props) {
    const t = useTranslator();
    const { assistant } = usePanel();
    const page = usePage<Partial<ScreensShowProps>>();
    const screensUrl = assistant?.screensUrl;
    const onScreen = page.component === 'Halogen/Screens/Show';
    const replaces = onScreen && page.props.saved?.isOwn ? page.props.saved : undefined;
    const [state, setState] = useState<'idle' | 'busy' | 'saved' | 'replaced'>('idle');
    const [savedUrl, setSavedUrl] = useState<string>();
    const source = { conversationId: conversation, toolCallId: toolCall };
    const shown =
        onScreen &&
        ((page.props.source?.conversationId === conversation && page.props.source.toolCallId === toolCall) ||
            page.url === savedUrl);

    const writing = (done: 'saved' | 'replaced') => ({
        onStart: () => setState('busy'),
        onSuccess: (next: { url: string }) => {
            setState(done);
            if (done === 'saved') setSavedUrl(next.url);
        },
        onError: toastErrors,
        onFinish: () => setState((now) => (now === 'busy' ? 'idle' : now)),
    });

    const heading = (
        <>
            <ItemMedia variant="icon">
                <LayoutDashboardIcon aria-hidden="true" />
            </ItemMedia>
            <ItemContent className="min-w-0">
                <ItemTitle>
                    <h4>{view.title}</h4>
                </ItemTitle>
                {view.description && !shown && <ItemDescription>{view.description}</ItemDescription>}
            </ItemContent>
        </>
    );
    if (shown) {
        return (
            <section aria-label={view.title}>
                <Item variant="outline" size="sm">
                    {heading}
                </Item>
            </section>
        );
    }

    return (
        <section aria-label={view.title} className="flex flex-col gap-4">
            <Item variant="outline" size="sm">
                {heading}
                <ItemFooter>
                    <ItemActions className="flex-wrap">
                        {view.url && (
                            <Button variant="outline" size="sm" render={<Link href={view.url} />}>
                                {t('assistant.screen.open')}
                            </Button>
                        )}
                        {screensUrl && (
                            <Button
                                variant="outline"
                                size="sm"
                                disabled={state !== 'idle'}
                                aria-busy={state === 'busy' || undefined}
                                onClick={() => router.post(screensUrl, { source }, writing('saved'))}
                            >
                                {t(state === 'saved' ? 'screens.saved' : 'screens.save')}
                            </Button>
                        )}
                        {screensUrl && replaces && (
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
                    </ItemActions>
                </ItemFooter>
            </Item>
            <ScreenView view={view} place="answer" />
        </section>
    );
}
