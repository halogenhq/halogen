import {
    afterWrites,
    colorClass,
    type MenuItem,
    type PanelTenant,
    type TenantItem,
    type TenantMenu as Menu,
} from '@halogenhq/core';
import { filterTenants, isOtherOrigin, isTenantSearchable } from '@halogenhq/core/tenant-menu';
import { Link, router, usePage } from '@inertiajs/react';
import { ChevronsUpDownIcon, CreditCardIcon, PlusIcon, SettingsIcon, type LucideIcon } from 'lucide-react';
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
import { useInitials } from '@/hooks/use-initials';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** An entry of the menu as it is drawn: a link, or a button that runs an action. */
const ENTRY =
    'flex w-full items-center gap-2 rounded-md px-1.5 py-1 text-start text-sm outline-hidden select-none hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground [&_svg]:size-4 [&_svg]:shrink-0';

/**
 * The tenant menu of a panel with tenants, after shadcn's team switcher: the current tenant's avatar, label and name,
 * which open the user's other tenants, each a link to the page the user is on under that tenant, then the host's items
 * and the links to the tenant's profile, its billing and the registration of a new tenant, each when the server sends
 * it, with the `tenantMenuItemsBefore` render hook above the tenants and `tenantMenuItemsAfter` above the registration.
 * It heads the sidebar, or the top bar of a panel whose navigation isn't in the sidebar, between the
 * `tenantMenuBefore` and `tenantMenuAfter` render hooks. A panel without the menu (`without_tenant_menu()`) sends no
 * `panel.tenant.menu`, and a menu without the switcher (`without_tenant_switcher()`) lists no tenants.
 *
 * The list is the optional shared prop `tenants`, which the menu asks for once it opens, after any save in flight, so
 * that a visit never reads the user's memberships. From ten tenants on it is searchable, as Filament's is; a search
 * field can't sit in a menu, whose items take the focus from it, so the menu is a popover of links and buttons.
 */
export function TenantMenu({ placement }: { placement: 'sidebar' | 'topbar' }) {
    const tenant = usePage().props.panel.tenant;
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
    const runner = useActionRunner('tenant-menu', `${tenant.url}/tenant-menu`);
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
                {item.shouldOpenUrlInNewTab ? (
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
                                <TenantTrigger tenant={tenant} />
                            </PopoverTrigger>
                        </SidebarMenuItem>
                    </SidebarMenu>
                ) : (
                    <PopoverTrigger ref={trigger} render={<Button variant="ghost" className="h-auto py-1" />}>
                        <TenantTrigger tenant={tenant} />
                    </PopoverTrigger>
                )}
                <PopoverContent className="min-w-56 gap-1 p-1" side="bottom" align="start">
                    <PopoverTitle className="sr-only">{t('tenancy.menu.label')}</PopoverTitle>
                    <RenderHook hook="tenantMenuItemsBefore" />
                    {!menu.withoutSwitcher && <TenantSwitcher open={open} onVisit={close} />}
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

/** The trigger's face: the tenant's avatar, then its label above its name, as the team switcher shows a team. */
function TenantTrigger({ tenant }: { tenant: PanelTenant }) {
    return (
        <>
            <TenantAvatar tenant={tenant} className="size-8" />
            <span className="grid flex-1 text-start text-sm leading-tight">
                {tenant.label && <span className="truncate text-xs text-muted-foreground">{tenant.label}</span>}
                <span className="truncate font-medium">{tenant.name}</span>
            </span>
            <ChevronsUpDownIcon aria-hidden="true" className="ms-auto size-4" />
        </>
    );
}

/**
 * The user's other tenants, which load as the menu opens, with a search field over them from ten on. Each leads to
 * the page that the user is on, under that tenant.
 */
function TenantSwitcher({ open, onVisit }: { open: boolean; onVisit: () => void }) {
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
        // A save in flight would race the reload for its flashed toast.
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
            {searchable && (
                <Input
                    type="search"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    aria-label={t('tenancy.menu.search.label')}
                    placeholder={t('tenancy.menu.search.placeholder')}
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
                                <TenantAvatar tenant={tenant} className="size-6" />
                                <span className="truncate">{tenant.name}</span>
                            </TenantLink>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

/**
 * A link of the menu: an Inertia visit on the page's origin, and a plain link with a full page load to another, as
 * another tenant's host with a tenant domain, or the panel's own host that registers a tenant.
 */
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
    if (isOtherOrigin(href, window.location.href)) {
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

/** A tenant's avatar, or else its initials. */
function TenantAvatar({ tenant, className }: { tenant: PanelTenant | TenantItem; className: string }) {
    const initials = useInitials();
    return (
        <Avatar aria-hidden="true" className={cn('rounded-lg after:rounded-lg', className)}>
            {tenant.avatarUrl && <AvatarImage src={tenant.avatarUrl} alt="" className="rounded-lg" />}
            {/* Decorative, as the image is: the tenant's name follows it. */}
            <AvatarFallback aria-hidden="true" className="rounded-lg text-foreground">
                {initials(tenant.name)}
            </AvatarFallback>
        </Avatar>
    );
}

function FallbackIcon({ icon: Fallback }: { icon: LucideIcon }) {
    return <Fallback aria-hidden="true" />;
}
