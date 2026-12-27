import { isMember, translator, type ErrorProps, type SharedProps } from '@halogenhq/core';
import { errorParts, errorTitle, parentItem, waysOn, type FailedPage, type WayOn } from '@halogenhq/core/error-page';
import { Head, usePage } from '@inertiajs/react';
import { Brand } from '@/components/brand-logo';
import { ErrorText } from '@/components/error-text';
import { PanelLink } from '@/components/panel-link';
import { Button } from '@/components/patterns/button';
import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { PanelProvider } from '@/lib/panel-context';
import type { LayoutProps } from '@/types';

type Props = Omit<ErrorProps, keyof SharedProps> & FailedPage;

// A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
export default function Error(props: Props) {
    return (
        <PanelProvider>
            <ErrorContent {...props} />
        </PanelProvider>
    );
}

function ErrorContent(failed: Props) {
    const props = usePage().props;
    const t = useTranslator();
    const title = errorTitle(t, failed);
    const member = isMember(props);
    const actions = (
        <div className={cn('flex flex-wrap gap-2', !member && 'justify-center')}>
            {waysOn(props, t, failed).map((way, index) => (
                <Button
                    key={way.to}
                    variant={index === 0 ? 'default' : 'outline'}
                    className="max-w-full"
                    {...leads(way)}
                >
                    <span className="truncate">{way.label}</span>
                </Button>
            ))}
        </div>
    );

    if (member) return actions;

    return (
        <main
            data-halogen-density={props.panel?.density}
            data-halogen-auth-page=""
            className="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-5 text-center sm:bg-sidebar sm:p-6"
        >
            <Head title={props.panel ? `${title} · ${props.panel.brandName}` : title} />
            {props.panel && <Brand panel={props.panel} />}
            <Card
                data-halogen-card=""
                data-halogen-auth-card=""
                className="w-full max-w-md [--card-spacing:0px] max-sm:rounded-none max-sm:bg-transparent max-sm:ring-0 sm:[--card-spacing:--spacing(6)]"
            >
                <CardContent className="flex flex-col items-center gap-5">
                    <div className="flex flex-col items-center gap-1">
                        {!failed.loadFailed && (
                            <p className="text-sm font-medium text-muted-foreground">{failed.error.status}</p>
                        )}
                        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                        <p className="mt-1 text-sm text-pretty text-muted-foreground">
                            <ErrorText parts={errorParts(t, failed)} />
                        </p>
                    </div>
                    {actions}
                </CardContent>
            </Card>
        </main>
    );
}

function leads(way: WayOn) {
    if (way.to === 'panel') return { render: <PanelLink href={way.url} /> };
    if (way.to === 'login') return { render: <a href={way.url} /> };
    return { onClick: () => (way.to === 'back' ? window.history.back() : window.location.reload()) };
}

Error.layout = (props: Props & SharedProps): LayoutProps => {
    const t = translator(props);
    const title = errorTitle(t, props);
    const item = parentItem(props);
    const parts = errorParts(t, props);
    return {
        title,
        description: parts.length === 1 ? parts[0].text : <ErrorText parts={parts} />,
        breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }],
    };
};
