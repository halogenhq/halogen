<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import { AuthLinkButton } from '@/components/auth-link';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The way out of a page that stands before the panel.
    const panel = usePanel();
    const t = useTranslator();
    const logOut = () => router.post(`${panel.current.path}/logout`, {}, { onSuccess: () => router.flushAll() });
</script>

<AuthLinkButton onclick={logOut}>{t('layout.user_menu.logout')}</AuthLinkButton>
