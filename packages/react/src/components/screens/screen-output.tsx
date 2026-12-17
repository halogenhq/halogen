import type { ScreenView as View, ScreensShowProps } from '@halogenhq/core';
import { changeScreen, saveScreen } from '@halogenhq/core/screens';
import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { ScreenView } from '@/components/screens/screen-view';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';

type Props = {
    view: View;
    conversation: string;
    toolCall: string;
};

// A screen in the conversation, at the conversation's width, which **Open as a page** gives the whole page. Saving names
// the call, whose screen the server reads, and on the page of a screen that the user saved, **Replace** gives it this
// one's parts.
export function ScreenOutput({ view, conversation, toolCall }: Props) {
    const t = useTranslator();
    const { assistant } = usePanel();
    const page = usePage<Partial<ScreensShowProps>>();
    const screensUrl = assistant?.screensUrl;
    const replaces =
        page.component === 'Halogen/Screens/Show' && page.props.saved?.isOwn ? page.props.saved : undefined;
    const [state, setState] = useState<'idle' | 'busy' | 'saved' | 'replaced'>('idle');
    const source = { conversationId: conversation, toolCallId: toolCall };

    const write = async (request: () => Promise<unknown>, done: 'saved' | 'replaced') => {
        setState('busy');
        try {
            await request();
            setState(done);
            void toast({ status: 'success', title: t(done === 'saved' ? 'screens.saved' : 'screens.replaced') });
        } catch {
            setState('idle');
            void toast({ status: 'danger', title: t('screens.failed') });
        }
    };

    return (
        <section aria-label={view.title} className="flex flex-col gap-3 rounded-lg border p-3">
            <h4 className="font-medium">{view.title}</h4>
            {view.description && <p className="text-muted-foreground">{view.description}</p>}
            <ScreenView view={view} heading="h5" />
            <div className="flex flex-wrap items-center gap-2">
                {view.url && (
                    <Button
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm', controlSurface)}
                        render={<Link href={view.url} />}
                    >
                        {t('assistant.screen.open')}
                    </Button>
                )}
                {screensUrl && (
                    <Button
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm', controlSurface)}
                        disabled={state !== 'idle'}
                        aria-busy={state === 'busy' || undefined}
                        onClick={() => void write(() => saveScreen(screensUrl, { source }), 'saved')}
                    >
                        {t(state === 'saved' ? 'screens.saved' : 'screens.save')}
                    </Button>
                )}
                {screensUrl && replaces && (
                    <Button
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm', controlSurface)}
                        disabled={state !== 'idle'}
                        onClick={() =>
                            void write(
                                () =>
                                    changeScreen(screensUrl, replaces.id, { source }).then(() =>
                                        router.reload({ only: ['saved', 'view'] }),
                                    ),
                                'replaced',
                            )
                        }
                    >
                        {t('screens.replace', { title: replaces.title })}
                    </Button>
                )}
            </div>
        </section>
    );
}
