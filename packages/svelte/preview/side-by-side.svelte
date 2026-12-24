<script lang="ts">
    import { Button } from '@/components/ui/button';
    import { scenes } from './scenes';

    let theme = $state<'light' | 'dark'>('light');
    let width = $state<'50%' | '390px'>('50%');
    const query = (scene: string) => `?scene=${scene}&theme=${theme}`;
</script>

<main class="flex flex-col gap-8 p-6">
    <header class="sticky top-0 z-10 flex items-center gap-2 bg-background py-2">
        <h1 class="me-auto font-semibold">Svelte, then React</h1>
        <Button variant="outline" onclick={() => (width = width === '50%' ? '390px' : '50%')}>Width: {width}</Button>
        <Button variant="outline" onclick={() => (theme = theme === 'light' ? 'dark' : 'light')}>Theme: {theme}</Button>
    </header>
    {#each ['chart', ...Object.keys(scenes)] as name (name)}
        <section class="flex flex-col gap-2">
            <h2 class="text-sm font-medium">{name}</h2>
            <div class="flex gap-2">
                {#each ['Svelte', 'React'] as renderer (renderer)}
                    <iframe
                        src={(renderer === 'Svelte' ? './' : './react/react.html') + query(name)}
                        title="{name} in {renderer}"
                        loading="lazy"
                        class="h-96 rounded-lg border"
                        style:width
                    ></iframe>
                {/each}
            </div>
        </section>
    {/each}
</main>
