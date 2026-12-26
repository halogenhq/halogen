import type { Resource } from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { Link, usePage, type InertiaLinkProps } from '@inertiajs/react';
import type { ComponentProps, ReactNode } from 'react';
import { CreateLink } from '@/components/create-link';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type Props = Pick<ComponentProps<typeof Button>, 'size'> & {
    resource: Resource;
    // A simple resource's opens a modal over the list.
    isSimple: boolean;
    icon?: ReactNode;
};

export function CreateButton({ resource, isSimple, icon, size }: Props) {
    const panel = usePanel();
    const t = useTranslator();
    return (
        <Button
            size={size}
            className="max-w-full"
            render={isSimple ? <ModalLink /> : <CreateLink href={`${panel.path}/${resource.slug}/create`} />}
        >
            {icon}
            <span className="truncate">{t('resources.actions.new', { label: resource.modelLabel })}</span>
        </Button>
    );
}

// It alone reads the page's address, as the button would render with every answer of the page's reloads.
function ModalLink(props: Omit<InertiaLinkProps, 'href'>) {
    const { url } = usePage();
    return <Link {...props} href={recordModalUrl(url, null)} {...RECORD_MODAL_VISIT} />;
}
