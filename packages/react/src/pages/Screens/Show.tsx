import { type SavedScreen, type ScreensShowProps, type SharedProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { ScreenActions } from '@/components/screens/screen-actions';
import { ScreenView } from '@/components/screens/screen-view';
import AppLayout from '@/layouts/app-layout';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = ScreensShowProps;

// A saved screen, or one of a conversation that nobody saved, resolved for the viewer.
export default function Show({ view }: Props) {
    return <ScreenView view={view} place="page" />;
}

Show.layout = ({ view, saved, source }: Props & SharedProps): PageLayout => [
    AppLayout,
    {
        title: view.title,
        description: saved && !saved.isOwn ? <Shared description={view.description} saved={saved} /> : view.description,
        actions: <ScreenActions saved={saved} source={source} />,
    },
];

// Another user's screen keeps the words that the model wrote for its owner: its title, its description, its headings,
// its labels and its text. Its figures are resolved for each viewer, and the header says whose its words are.
function Shared({ description, saved }: { description?: string; saved: SavedScreen }) {
    const t = useTranslator();
    const date = formatDate(saved.updatedAt, {
        format: 'date',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });
    const name = saved.owner?.name ?? t('screens.former_user');
    return (
        <>
            {description}
            <span className="block">{t('screens.written_by', { name, date: date?.text ?? '' })}</span>
        </>
    );
}
