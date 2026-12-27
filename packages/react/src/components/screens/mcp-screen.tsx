import type { McpScreen, Translator } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { cappedTotal, paginationSummary } from '@halogenhq/core/table';
import { ScreenView } from '@/components/screens/screen-view';
import { Button } from '@/components/patterns/button';
import {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { PanelProvider } from '@/lib/panel-context';

type Props = { answer: McpScreen; isStale: boolean };

// A screen in an AI client, whose frame is the card's edge. One of another build shows its title and the way to the panel.
export function McpScreenCard(props: Props) {
    return (
        <PanelProvider>
            <Screen {...props} />
        </PanelProvider>
    );
}

function Screen({ answer: { screen, data, readAt, panel }, isStale }: Props) {
    const t = useTranslator();
    const range = isStale ? undefined : rangeOf(data, t);
    return (
        <main aria-label={screen.title}>
            <Card size="sm" className="gap-0 rounded-none py-0 ring-0">
                <CardHeader className="px-4 py-2.5">
                    <CardTitle>
                        <h4>{screen.title}</h4>
                    </CardTitle>
                    {range && <CardAction className="text-sm text-muted-foreground tabular-nums">{range}</CardAction>}
                    {screen.description && <CardDescription>{screen.description}</CardDescription>}
                </CardHeader>
                {!isStale && (
                    <CardContent className="min-w-0 px-0">
                        <ScreenView view={screen} place="answer" />
                    </CardContent>
                )}
                <CardFooter className="justify-between gap-3 rounded-none bg-transparent px-4 py-2.5">
                    <ReadAt at={readAt} />
                    <Button variant="outline" size="sm" render={<a href={screen.url ?? panel.url} />}>
                        {t('screens.open_in_panel')}
                    </Button>
                </CardFooter>
            </Card>
        </main>
    );
}

// The client keeps an old card in its chat, which says when it was true.
function ReadAt({ at }: { at: string }) {
    const t = useTranslator();
    const date = formatDate(at, { format: 'dateTime', locale: useFormattingLocale(), timeZone: useTimeZone() });
    if (!date) return null;
    return (
        <time dateTime={date.machine} className="min-w-0 text-xs text-muted-foreground">
            {t('screens.read_at', { time: date.text })}
        </time>
    );
}

// Which records of its list the screen's one table shows, as the list's own pager says it.
function rangeOf(data: McpScreen['data'], t: Translator): string | undefined {
    const [part, ...others] = Object.values(data);
    if (part?.type !== 'table' || others.length > 0) return undefined;
    const { records, resource } = part.table;
    return paginationSummary(records, resource, t, cappedTotal(records, resource.table.countLimit));
}
