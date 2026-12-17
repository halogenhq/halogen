import { translator, type ScreensIndexProps, type SharedProps } from '@halogenhq/core';
import { PanelLink } from '@/components/panel-link';
import AppLayout from '@/layouts/app-layout';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = ScreensIndexProps;

export default function Index({ screens }: Props) {
    const t = useTranslator();
    if (screens.length === 0) {
        return <p className="text-sm text-muted-foreground">{t('screens.empty')}</p>;
    }
    return (
        <ul className="flex flex-col gap-2">
            {screens.map((screen) => (
                <li key={screen.id}>
                    <PanelLink href={screen.url}>{screen.title}</PanelLink>
                </li>
            ))}
        </ul>
    );
}

Index.layout = (props: Props & SharedProps): PageLayout => [AppLayout, { title: translator(props)('screens.title') }];
