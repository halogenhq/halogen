import {
    describeError,
    errorDescription,
    isMember,
    matches,
    navigationItems,
    translator,
    type ErrorProps,
    type SharedProps,
} from '@halogenhq/core';
import { Head, usePage } from '@inertiajs/react';
import { PanelLink } from '@/components/panel-link';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { PanelProvider } from '@/lib/panel-context';
import type { LayoutProps } from '@/types';

type Props = Omit<ErrorProps, keyof SharedProps> & {
    // What the page says in place of its status's message, as for a host's page that doesn't render.
    description?: string;
    // A page whose code failed to load says so in place of its status, and offers to load it again.
    loadFailed?: boolean;
};

// A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
// A page opened in a new tab has no way back, so a logged-in user also has a link to the page's list, such as Posts, or to
// the panel's home, and a guest the login.
export default function Error(props: Props) {
    return (
        <PanelProvider>
            <ErrorContent {...props} />
        </PanelProvider>
    );
}

function ErrorContent({ error, description, loadFailed }: Props) {
    const props = usePage().props;
    const t = useTranslator();
    const title = loadFailed ? t('errors.load_failed') : describeError(t, error.status).title;
    const member = isMember(props);
    const list = member ? parentItem(props) : undefined;
    const actions = (
        <div className={cn('flex flex-wrap gap-2', !member && 'justify-center')}>
            {window.history.length > 1 && (
                <Button variant="outline" onClick={() => window.history.back()}>
                    {t('errors.actions.back')}
                </Button>
            )}
            {loadFailed ? (
                <Button onClick={() => window.location.reload()}>{t('errors.actions.reload')}</Button>
            ) : props.auth?.user ? (
                <Button render={<PanelLink href={list?.url ?? props.panel.homeUrl ?? (props.panel.path || '/')} />}>
                    {t('errors.actions.go_to', { label: list?.label ?? homeLabel(props, t) })}
                </Button>
            ) : (
                props.panel?.loginUrl && (
                    <Button render={<a href={props.panel.loginUrl} />}>{t('errors.actions.login')}</Button>
                )
            )}
        </div>
    );

    if (member) return actions;

    return (
        <main
            data-halogen-density={props.panel?.density}
            className="flex min-h-svh flex-col items-center justify-center gap-4 bg-background p-4 md:p-6 text-center"
        >
            <Head title={title} />
            <div className="flex max-w-md flex-col items-center gap-1">
                {!loadFailed && <p className="text-sm font-medium text-muted-foreground">{error.status}</p>}
                <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                <p className="mt-1 text-sm text-pretty text-muted-foreground">
                    {description ?? errorDescription(t, error)}
                </p>
            </div>
            {actions}
        </main>
    );
}

// The navigation's item that the panel's home leads to, such as a portal's drafts, the dashboard when the home is the
// panel's own, or else the panel.
function homeLabel({ panel }: SharedProps, t: ReturnType<typeof useTranslator>) {
    if (panel.homeUrl === undefined) return panel.homeLabel ?? t('pages.dashboard.title');
    const item = navigationItems(panel.navigation ?? []).find((candidate) => candidate.url === panel.homeUrl);
    return item?.label ?? panel.brandName;
}

// The sidebar's item that the page's URL sits under, such as Posts.
function parentItem({ panel }: Partial<SharedProps>) {
    const url = window.location.pathname + window.location.search;
    return navigationItems(panel?.navigation ?? []).find(
        (candidate) => candidate.url !== url && matches(candidate.activePattern, url),
    );
}

Error.layout = (props: Props & SharedProps): LayoutProps => {
    const t = translator(props);
    const title = props.loadFailed ? t('errors.load_failed') : describeError(t, props.error.status).title;
    const item = parentItem(props);
    return {
        title,
        description: props.description ?? errorDescription(t, props.error),
        breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }],
    };
};
