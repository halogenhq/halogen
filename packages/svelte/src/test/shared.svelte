<script lang="ts">
    import { useTimeZone } from '@/lib/format';
    import { useDirection, useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';

    // What reads each part of the panel's context, and tells as it reads it.
    let { read }: { read: (part: 'brand' | 'user' | 'words') => void } = $props();
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const direction = useDirection();
    const timeZone = useTimeZone();

    const brand = $derived.by(() => (read('brand'), `The Forge ${panel.current.tenant?.name ?? ''}`));
    const user = $derived.by(() => (read('user'), auth.current.user?.name));
    const words = $derived.by(() => (read('words'), `${t('pages.dashboard.title')} ${timeZone.current}`));
</script>

<p>{brand}</p>
<p>{user}</p>
<p dir={direction.current}>{words}</p>
