<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import LogInIcon from '@lucide/svelte/icons/log-in';
    import { Button } from '@/components/patterns/button';
    import { SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
    import { useTranslator } from '@/lib/i18n';

    let { placement, url }: { placement: 'sidebar' | 'topbar'; url: string } = $props();
    const t = useTranslator();
</script>

{#snippet link({ props }: { props: Record<string, unknown> })}
    <Link {...props} href={url}>
        <LogInIcon aria-hidden="true" />
        <span>{t('layout.user_menu.login')}</span>
    </Link>
{/snippet}

{#if placement === 'sidebar'}
    <SidebarMenu>
        <SidebarMenuItem><SidebarMenuButton render={link} /></SidebarMenuItem>
    </SidebarMenu>
{:else}
    <Button variant="ghost" size="sm" render={link} />
{/if}
