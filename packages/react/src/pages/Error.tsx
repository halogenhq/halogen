import {
    describeError,
    isMember,
    matches,
    navigationItems,
    translator,
    type ErrorProps,
    type SharedProps,
} from '@halogenhq/core';
import { Head, Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = Omit<ErrorProps, keyof SharedProps> & {
    /** What the page says in place of its status's message, as for a host's page that doesn't render. */
    description?: string;
};

/**
 * The page of a visit that failed, such as to a record that doesn't exist or a page the policy denies. A member of the
 * panel sees it inside the panel's layout, under breadcrumbs to the sidebar's item that the URL belongs to; anyone
 * else on a page of its own. A `403` shows the policy's message, and a `410` what expired, both written for the user.
 * Go back returns where the user came from, and a logged-in user, a member or not, also has a link to the panel's
 * home, named by what it leads to, which a page opened in a new tab offers alone; a guest is offered the login.
 */
export default function Error({ error, description: own }: Props) {
    const props = usePage().props;
    const t = useTranslator();
    const { title, description } = describeError(t, error.status);
    const member = isMember(props);
    const message =
        own ?? ((error.status === 403 || error.status === 410) && error.message ? error.message : description);
    const actions = (
        <div className="flex flex-wrap justify-center gap-2">
            {window.history.length > 1 && (
                <Button variant="outline" className="h-control" onClick={() => window.history.back()}>
                    {t('errors.actions.back')}
                </Button>
            )}
            {props.auth?.user ? (
                <Button className="h-control" render={<Link href={props.panel.homeUrl ?? props.panel.path} />}>
                    {t('errors.actions.go_to', { label: homeLabel(props, t) })}
                </Button>
            ) : (
                props.panel?.loginUrl && (
                    <Button className="h-control" render={<a href={props.panel.loginUrl} />}>
                        {t('errors.actions.login')}
                    </Button>
                )
            )}
        </div>
    );

    if (member) {
        return (
            <div className="flex flex-col items-start gap-region">
                <p className="page-description">{message}</p>
                {actions}
            </div>
        );
    }

    return (
        <main
            data-halogen-density={props.panel?.density}
            className="flex min-h-svh flex-col items-center justify-center gap-region bg-background p-page text-center"
        >
            <Head title={title} />
            <div className="flex max-w-md flex-col items-center gap-1">
                <p className="text-label text-muted-foreground">{error.status}</p>
                <h1 className="page-title">{title}</h1>
                <p className="page-description">{message}</p>
            </div>
            {actions}
        </main>
    );
}

/**
 * What the panel's home is called: the navigation's item that it leads to, such as a portal's drafts, the dashboard
 * when the panel's home is its own, or else the panel.
 */
function homeLabel({ panel }: SharedProps, t: ReturnType<typeof useTranslator>) {
    if (!panel.homeUrl) return t('pages.dashboard.title');
    const item = navigationItems(panel.navigation ?? []).find((candidate) => candidate.url === panel.homeUrl);
    return item?.label ?? panel.brandName;
}

/** A member's error page in the panel's layout, with the sidebar's item of the URL, such as Posts, before the error. */
Error.layout = (props: Props & SharedProps): LayoutProps => {
    const { title } = describeError(translator(props), props.error.status);
    const url = window.location.pathname + window.location.search;
    const item = navigationItems(props.panel?.navigation ?? []).find(
        (candidate) => candidate.url !== url && matches(candidate.activePattern, url),
    );
    return { title, breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }] };
};
