<script setup lang="ts">
import { ref } from 'vue';
import { Button } from '@/components/ui/button';
import { scenes } from './scenes';

const theme = ref<'light' | 'dark'>('light');
const width = ref<'50%' | '390px'>('50%');
const query = (scene: string) => `?scene=${scene}&theme=${theme.value}`;
</script>

<template>
    <main class="flex flex-col gap-8 p-6">
        <header class="sticky top-0 z-10 flex items-center gap-2 bg-background py-2">
            <h1 class="me-auto font-semibold">Vue, then React</h1>
            <Button variant="outline" @click="width = width === '50%' ? '390px' : '50%'">Width: {{ width }}</Button>
            <Button variant="outline" @click="theme = theme === 'light' ? 'dark' : 'light'">Theme: {{ theme }}</Button>
        </header>
        <section v-for="name in ['chart', ...Object.keys(scenes)]" :key="name" class="flex flex-col gap-2">
            <h2 class="text-sm font-medium">{{ name }}</h2>
            <div class="flex gap-2">
                <iframe
                    v-for="renderer in ['Vue', 'React']"
                    :key="renderer"
                    :src="(renderer === 'Vue' ? './' : './react/react.html') + query(name)"
                    :title="`${name} in ${renderer}`"
                    loading="lazy"
                    class="h-96 rounded-lg border"
                    :style="{ width }"
                />
            </div>
        </section>
    </main>
</template>
