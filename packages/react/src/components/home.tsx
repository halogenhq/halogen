import {
    hiddenResourceText,
    homeGroups,
    homeRecords,
    type DashboardProps,
    type HiddenResource,
    type HomeGuide,
    type HomeItem,
    type HomeRecord,
} from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { ArrowUpRightIcon, CopyIcon, EyeOffIcon, PlusIcon } from 'lucide-react';
import { useId, type ReactNode } from 'react';
import { PanelLink } from '@/components/panel-link';
import { Button } from '@/components/patterns/button';
import { linkElement, NavIcon } from '@/components/shell/nav-main';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { useBrowserState } from '@/hooks/use-hydrated';
import { copyText } from '@/lib/clipboard';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// The panel's home without a dashboard of the host's.
export function Home({ guide, hiddenResources = [] }: Pick<DashboardProps, 'guide' | 'hiddenResources'>) {
    const t = useTranslator();
    const auth = useAuth();
    const panel = usePanel();
    const [records] = useBrowserState<HomeRecord[]>(
        () => [],
        () => homeRecords({ auth, panel }),
    );
    const groups = homeGroups(panel);
    if (!guide && hiddenResources.length === 0 && records.length === 0 && groups.length === 0)
        return <p className="text-sm text-muted-foreground">{t('home.empty')}</p>;
    return (
        <div className="flex flex-col gap-6">
            {hiddenResources.length > 0 && <HiddenResources resources={hiddenResources} />}
            {guide && <Guide guide={guide} />}
            {records.length > 0 && (
                <HomeSection title={t('home.recent')}>
                    <RecentRecords records={records} />
                </HomeSection>
            )}
            {groups.map(({ label, items }, index) => (
                <HomeSection key={index} title={label}>
                    <ItemGroup className="grid grid-cols-[repeat(auto-fill,minmax(min(20rem,100%),1fr))]">
                        {items.map((item, index) => (
                            <PageCard key={index} {...item} />
                        ))}
                    </ItemGroup>
                </HomeSection>
            ))}
        </div>
    );
}

function HomeSection({ title, children }: { title?: string; children: ReactNode }) {
    const id = useId();
    if (!title) return children;
    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h2 id={id} className="text-sm font-medium wrap-anywhere text-muted-foreground">
                {title}
            </h2>
            {children}
        </section>
    );
}

// The page's link covers its card, under the button that creates a record.
function PageCard({ item, create }: HomeItem) {
    const { path } = usePanel();
    const t = useTranslator();
    return (
        <Item
            role="listitem"
            variant="outline"
            data-halogen-card=""
            className="relative flex-nowrap rounded-xl bg-card px-4 has-[a:hover]:bg-muted/50"
        >
            <ItemMedia variant="icon" className="text-muted-foreground">
                <NavIcon link={item} />
            </ItemMedia>
            <ItemContent className="min-h-7 min-w-0 justify-center">
                <ItemTitle className="line-clamp-2 wrap-anywhere">
                    {linkElement(
                        path,
                        { url: item.url, newTab: item.openUrlInNewTab, active: false },
                        {
                            className:
                                'outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring',
                            children: item.label,
                        },
                    )}
                </ItemTitle>
            </ItemContent>
            {create && (
                <Button
                    variant="outline"
                    size="sm"
                    className="relative z-1 shrink-0"
                    aria-label={t('resources.actions.new', { label: create.modelLabel })}
                    render={<PanelLink href={create.url} />}
                >
                    <PlusIcon data-icon="inline-start" />
                    {t('home.new')}
                </Button>
            )}
        </Item>
    );
}

function RecentRecords({ records }: { records: HomeRecord[] }) {
    return (
        <Card data-halogen-card="" className="py-0">
            <ItemGroup className="gap-0 divide-y">
                {records.map((record) => (
                    <div key={record.url} role="listitem">
                        <RecordRow record={record} />
                    </div>
                ))}
            </ItemGroup>
        </Card>
    );
}

function RecordRow({ record }: { record: HomeRecord }) {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const opened = record.openedAt ? formatDate(record.openedAt, { format: 'since', locale, timeZone }) : null;
    return (
        <Item
            className="flex-nowrap rounded-none border-0 px-4 focus-visible:ring-inset pointer-coarse:min-h-11"
            render={<PanelLink href={record.url} />}
        >
            <ItemMedia variant="icon" className="text-muted-foreground">
                <NavIcon link={record} />
            </ItemMedia>
            {/* The resource's name wraps under a title that leaves it no room. */}
            <ItemContent className="min-w-0 flex-row flex-wrap items-baseline gap-x-2 gap-y-0">
                <span className="max-w-full truncate font-medium">{record.title}</span>
                <span className="max-w-full truncate text-muted-foreground">{record.label}</span>
            </ItemContent>
            {opened && (
                <time dateTime={opened.machine} title={opened.full} className="shrink-0 text-muted-foreground">
                    {opened.text}
                </time>
            )}
        </Item>
    );
}

function HiddenResources({ resources }: { resources: HiddenResource[] }) {
    const t = useTranslator();
    return (
        <Item variant="outline" className="flex-nowrap items-start bg-card px-4">
            <ItemMedia variant="icon" className="h-lh text-muted-foreground">
                <EyeOffIcon aria-hidden="true" />
            </ItemMedia>
            <ItemContent role="list" className="min-w-0">
                {resources.map((resource, index) => {
                    const [before, after] = hiddenResourceText(t, resource);
                    return (
                        <p key={index} role="listitem" className="wrap-anywhere">
                            {before}
                            <code className="font-mono">{resource.policyMethod}</code>
                            {after}
                        </p>
                    );
                })}
            </ItemContent>
        </Item>
    );
}

// What a panel without a resource needs first.
function Guide({ guide }: { guide: HomeGuide }) {
    const t = useTranslator();
    return (
        <div className="flex max-w-2xl flex-col items-start gap-4">
            <Card data-halogen-card="" className="w-full gap-0 pb-0">
                <CardHeader>
                    <CardTitle>
                        <h2>{t('home.resource')}</h2>
                    </CardTitle>
                    <CardDescription>{t('home.resource_description')}</CardDescription>
                </CardHeader>
                <CardContent className="py-4">
                    <Item variant="outline" className="flex-nowrap border-input py-2">
                        <ItemContent className="min-w-0">
                            <code className="font-mono wrap-anywhere">{guide.resourceCommand}</code>
                        </ItemContent>
                        <CopyButton text={guide.resourceCommand} />
                    </Item>
                </CardContent>
                <GuideRow title={t('home.dashboard')} text={guide.dashboardCommand} />
                <GuideRow title={t('home.access')} text={guide.accessFile}>
                    {guide.isLocal && <ItemDescription>{t('home.access_local')}</ItemDescription>}
                </GuideRow>
            </Card>
            <a
                href={guide.docsUrl}
                target="_blank"
                rel="noopener noreferrer"
                className="relative hit-area inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
            >
                <span className="underline underline-offset-4">{t('home.docs')}</span>
                <ArrowUpRightIcon aria-hidden="true" className="size-3.5" />
            </a>
        </div>
    );
}

// Its text is a command or a file to copy.
function GuideRow({ title, text, children }: { title: string; text: string; children?: ReactNode }) {
    return (
        <Item className="flex-nowrap rounded-none border-0 border-t border-border py-3 ps-4 pe-7">
            <ItemContent className="min-w-0">
                <ItemTitle>{title}</ItemTitle>
                {children}
                <code className="font-mono text-xs wrap-anywhere text-muted-foreground">{text}</code>
            </ItemContent>
            <CopyButton text={text} />
        </Item>
    );
}

function CopyButton({ text }: { text: string }) {
    const t = useTranslator();
    return (
        <ItemActions>
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                className="text-muted-foreground"
                aria-label={t('table.copy', { label: text })}
                onClick={() => void copyText(text, t)}
            >
                <CopyIcon aria-hidden="true" />
            </Button>
        </ItemActions>
    );
}
