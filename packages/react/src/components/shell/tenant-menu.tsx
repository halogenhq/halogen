import {
    afterWrites,
    colorClass,
    pageAddress,
    type MenuItem,
    type PanelTenant,
    type TenantMenu as Menu,
    initials,
} from '@halogenhq/core';
import { filterTenants, isOtherOrigin, isTenantSearchable } from '@halogenhq/core/tenant-menu';
import { Link, router, usePage } from '@inertiajs/react';
import { CheckIcon, ChevronsUpDownIcon, CreditCardIcon, PlusIcon, SettingsIcon, type LucideIcon } from 'lucide-react';
import { type ReactNode, useEffect, useId, useRef, useState } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { Separator } from '@/components/ui/separator';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { Skeleton } from '@/components/ui/skeleton';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { fieldSurface } from '@/components/fields/control-state';

const ENTRY =
    'flex w-full items-center gap-2 rounded-md px-1.5 py-1 text-start text-sm outline-hidden select-none hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground [&_svg]:size-4 [&_svg]:shrink-0';

// The list of tenants is the optional prop `tenants`, asked for once the menu opens, so that a visit never reads the
// user's memberships. A search field can't sit in a menu, whose items take the focus from it, so this is a popover.
export function TenantMenu({ placement }: { placement: 'sidebar' | 'topbar' }) {
    const { tenant } = usePanel();
    if (!tenant?.menu) return null;
    return (
        <>
            <RenderHook hook="tenantMenuBefore" />
            <TenantPopover tenant={tenant} menu={tenant.menu} placement={placement} />
            <RenderHook hook="tenantMenuAfter" />
        </>
    );
}

function TenantPopover({
    tenant,
    menu,
    placement,
}: {
    tenant: PanelTenant;
    menu: Menu;
    placement: 'sidebar' | 'topbar';
}) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const trigger = useRef<HTMLButtonElement>(null);
    const runner = useActionRunner({ slug: 'tenant-menu', resourceUrl: `${tenant.url}/tenant-menu` });
    const close = () => setOpen(false);

    const entry = (item: MenuItem, fallback?: LucideIcon) => {
        const className = cn(ENTRY, item.color && colorClass(item.color, 'text'));
        const content = (
            <>
                {item.icon ? <Icon name={item.icon} /> : fallback && <FallbackIcon icon={fallback} />}
                <span className="truncate">{item.label}</span>
            </>
        );
        if (item.action) {
            const action = item.action;
            const url = `${tenant.url}/tenant-menu/actions/${encodeURIComponent(action.name)}`;
            return (
                <li key={action.name}>
                    <button
                        type="button"
                        className={className}
                        onClick={() => {
                            close();
                            // The modal outlives the menu, so the focus returns to the menu's trigger.
                            runner.run(action, url, trigger.current, { onSuccess: () => router.flushAll() });
                        }}
                    >
                        {content}
                    </button>
                </li>
            );
        }
        const url = item.url ?? '';
        return (
            <li key={url}>
                {item.openUrlInNewTab ? (
                    <a href={url} target="_blank" rel="noopener noreferrer" className={className} onClick={close}>
                        {content}
                    </a>
                ) : (
                    <TenantLink href={url} className={className} onClick={close}>
                        {content}
                    </TenantLink>
                )}
            </li>
        );
    };

    const items = [
        ...(menu.items ?? []).map((item) => entry(item)),
        menu.profile && entry(menu.profile, SettingsIcon),
        menu.billing && entry(menu.billing, CreditCardIcon),
    ].filter(Boolean);

    return (
        <>
            <Popover open={open} onOpenChange={setOpen}>
                {placement === 'sidebar' ? (
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <PopoverTrigger
                                ref={trigger}
                                render={<SidebarMenuButton size="lg" className="data-open:bg-sidebar-accent" />}
                            >
                                <RailInitials name={tenant.name} />
                                <TenantTrigger tenant={tenant} muted="text-sidebar-muted" />
                            </PopoverTrigger>
                        </SidebarMenuItem>
                    </SidebarMenu>
                ) : (
                    // As high as its placeholder, whether or not the tenant has a label line.
                    <PopoverTrigger ref={trigger} render={<Button variant="ghost" className="h-10" />}>
                        <TenantTrigger tenant={tenant} muted="text-muted-foreground" />
                    </PopoverTrigger>
                )}
                <PopoverContent className="min-w-56 gap-1 p-1" side="bottom" align="start">
                    <PopoverTitle className="sr-only">{t('tenancy.menu.label')}</PopoverTitle>
                    <RenderHook hook="tenantMenuItemsBefore" />
                    {!menu.withoutSwitcher && <TenantSwitcher current={tenant} open={open} onVisit={close} />}
                    {items.length > 0 && (
                        <>
                            {!menu.withoutSwitcher && <Separator />}
                            <ul>{items}</ul>
                        </>
                    )}
                    <RenderHook hook="tenantMenuItemsAfter" />
                    {menu.registration && (
                        <>
                            {(!menu.withoutSwitcher || items.length > 0) && <Separator />}
                            <ul>{entry(menu.registration, PlusIcon)}</ul>
                        </>
                    )}
                </PopoverContent>
            </Popover>
            {runner.modal}
        </>
    );
}

// The brand row above already shows the logo, which a tenant's avatar often repeats, so the trigger names the tenant
// alone. The rail has no room for the name, and shows its initials there instead. The label is muted in the tone of
// the surface under the trigger, which the sidebar's accent replaces as it opens.
function TenantTrigger({ tenant, muted }: { tenant: PanelTenant; muted: string }) {
    return (
        <>
            <span className="grid flex-1 text-start text-sm leading-tight">
                {tenant.label && <span className={cn('truncate text-xs', muted)}>{tenant.label}</span>}
                <span className="truncate font-medium">{tenant.name}</span>
            </span>
            <ChevronsUpDownIcon aria-hidden="true" className="ms-auto size-4" />
        </>
    );
}

// Drawn on the rail alone, so the trigger's text is the tenant's name wherever the name shows. On the card, with the
// avatar's hairline, since the sidebar's accent marks the current item.
function RailInitials({ name }: { name: string }) {
    const { collapsed } = useShellSidebar();
    return collapsed && <TenantAvatar name={name} className="size-8" fallbackClassName="bg-card" />;
}

// The current tenant leads, checked, and the others follow under "Switch to".
function TenantSwitcher({ current, open, onVisit }: { current: PanelTenant; open: boolean; onVisit: () => void }) {
    const t = useTranslator();
    const page = usePage();
    const tenants = page.props.tenants;
    // The server leaves `rescuedProps` out when it rescued none.
    const loaded = tenants !== undefined || new Set(page.rescuedProps).has('tenants');
    const [search, setSearch] = useState('');
    const fetching = useRef(false);
    const heading = useId();

    useEffect(() => {
        if (!open || loaded || fetching.current) return;
        fetching.current = true;
        // The page that a save in flight lands on would replace what loads before it.
        void afterWrites().then(() =>
            router.reload({ only: ['tenants'], preserveErrors: true, onFinish: () => (fetching.current = false) }),
        );
    }, [open, loaded]);

    if (!loaded) {
        return (
            <div className="flex flex-col gap-1 p-1" aria-busy="true" aria-label={t('controls.pending')}>
                <Skeleton className="h-6 w-full" />
                <Skeleton className="h-6 w-3/4" />
            </div>
        );
    }
    const all = tenants ?? [];
    if (all.length === 0) return null;
    const searchable = isTenantSearchable(all);
    const shown = searchable ? filterTenants(all, search) : all;
    return (
        <div className="flex flex-col gap-1">
            <p aria-current="true" className={cn(ENTRY, 'pointer-events-none')}>
                <TenantAvatar name={current.name} avatarUrl={current.avatarUrl} className="size-6" />
                <span className="truncate">{current.name}</span>
                <CheckIcon aria-hidden="true" className="ms-auto size-4" />
            </p>
            {searchable && (
                <Input
                    type="search"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    aria-label={t('tenancy.menu.search.label')}
                    placeholder={t('tenancy.menu.search.placeholder')}
                    className={fieldSurface}
                />
            )}
            <p className="px-1.5 py-1 text-xs text-muted-foreground" id={heading}>
                {t('tenancy.menu.switch')}
            </p>
            {shown.length === 0 ? (
                <p className="px-1.5 py-1 text-sm text-muted-foreground" role="status">
                    {t('tenancy.menu.search.empty')}
                </p>
            ) : (
                <ul aria-labelledby={heading}>
                    {shown.map((tenant) => (
                        <li key={tenant.url}>
                            <TenantLink href={tenant.url} className={ENTRY} onClick={onVisit}>
                                <TenantAvatar name={tenant.name} avatarUrl={tenant.avatarUrl} className="size-6" />
                                <span className="truncate">{tenant.name}</span>
                            </TenantLink>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

// Another origin, such as another tenant's domain, loads in full.
function TenantLink({
    href,
    className,
    onClick,
    children,
}: {
    href: string;
    className: string;
    onClick: () => void;
    children: ReactNode;
}) {
    if (isOtherOrigin(href, pageAddress())) {
        return (
            <a href={href} className={className} onClick={onClick}>
                {children}
            </a>
        );
    }
    return (
        <Link href={href} className={className} onClick={onClick}>
            {children}
        </Link>
    );
}

function TenantAvatar({
    name,
    avatarUrl,
    className,
    fallbackClassName,
}: {
    name: string;
    avatarUrl?: string;
    className: string;
    fallbackClassName?: string;
}) {
    return (
        <Avatar aria-hidden="true" className={cn('rounded-lg after:rounded-lg', className)}>
            {avatarUrl && <AvatarImage src={avatarUrl} alt="" className="rounded-lg" />}
            {/* Decorative, as the image is: the tenant's name follows it. */}
            <AvatarFallback aria-hidden="true" className={cn('rounded-lg text-foreground', fallbackClassName)}>
                {initials(name)}
            </AvatarFallback>
        </Avatar>
    );
}

function FallbackIcon({ icon: Fallback }: { icon: LucideIcon }) {
    return <Fallback aria-hidden="true" />;
}
