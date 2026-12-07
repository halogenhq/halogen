import { describeError, isMember, translator, type ErrorProps, type SharedProps } from '@halogenhq/core';
import { Head, Link, usePage } from '@inertiajs/react';
import { matches } from '@/components/nav-main';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = ErrorProps & {
    /** What the page says in place of its status's message, as for a host's page that doesn't render. */
    description?: string;
};

/**
 * The page of a visit that failed, such as to a record that doesn't exist or a page the policy denies. A member of the
 * panel sees it inside the panel's layout, under breadcrumbs to the sidebar's item that the URL belongs to; anyone
 * else on a page of its own, which offers a guest the login. A `403` shows the policy's message, and a `410` what
 * expired, both written for the user.
 */
export default function Error({ error, description: own }: Props) {
    const props = usePage<SharedProps>().props;
    const t = useTranslator();
    const { title, description } = describeError(t, error.status);
    const member = isMember(props);
    const message =
        own ?? ((error.status === 403 || error.status === 410) && error.message ? error.message : description);
    const actions = (
        <div className="flex flex-wrap gap-2">
            {window.history.length > 1 && (
                <Button variant="outline" onClick={() => window.history.back()}>
                    {t('errors.actions.back')}
                </Button>
            )}
            {member ? (
                <Button render={<Link href={props.panel.homeUrl ?? props.panel.path} />}>
                    {t('errors.actions.dashboard')}
                </Button>
            ) : (
                props.panel?.loginUrl && (
                    <Button render={<a href={props.panel.loginUrl} />}>{t('errors.actions.login')}</Button>
                )
            )}
        </div>
    );

    if (member) {
        return (
            <div className="flex flex-col items-start gap-4">
                <p className="text-muted-foreground">{message}</p>
                {actions}
            </div>
        );
    }

    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-2 p-6 text-center">
            <Head title={title} />
            <p className="text-sm font-medium text-muted-foreground">{error.status}</p>
            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
            <p className="mb-4 text-muted-foreground">{message}</p>
            {actions}
        </main>
    );
}

/** A member's error page in the panel's layout, with the sidebar's item of the URL, such as Posts, before the error. */
Error.layout = (props: Props & SharedProps): LayoutProps => {
    const { title } = describeError(translator(props), props.error.status);
    const url = window.location.pathname + window.location.search;
    const item = props.panel?.navigation
        ?.flatMap((group) => group.items)
        .find((candidate) => candidate.url !== url && matches(candidate.activePattern, url));
    return { title, breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }] };
};
