<script lang="ts">
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // Loads the column's next records as it scrolls into view.
    let { loading, label, onMore }: { label: string; loading: boolean; onMore: () => void } = $props();

    const t = useTranslator();
    function follow(button: HTMLElement) {
        if (loading) return;
        const observer = new IntersectionObserver(
            (entries) => {
                if (entries.at(-1)!.isIntersecting) onMore();
            },
            // Before the user reaches the end of the column, which scrolls on its own.
            { root: button.parentElement, rootMargin: '0px 0px 25% 0px' },
        );
        observer.observe(button);
        return () => observer.disconnect();
    }
</script>

<Button {@attach follow} variant="ghost" size="sm" aria-label={label} disabled={loading} onclick={onMore}>
    {t('table.board.more')}
</Button>
