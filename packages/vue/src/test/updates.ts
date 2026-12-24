import { defineComponent, h, onMounted, onUpdated, type Component } from 'vue';
import { elementOf } from '@/lib/element-of';

const updates: string[] = [];

// `Part`, which adds its link's address to the updates as it draws. A test mocks the part's module with it.
export function counted(Part: Component): Component {
    return defineComponent({
        inheritAttrs: false,
        setup(_, { attrs, slots, expose }) {
            let drawn: Parameters<typeof elementOf>[0];
            const note = () => updates.push(elementOf(drawn)?.closest('a')?.getAttribute('href') ?? 'menu');
            onMounted(note);
            onUpdated(note);
            expose();
            return () => h(Part, { ...attrs, ref: (part: unknown) => (drawn = part as typeof drawn) }, slots);
        },
    });
}

// The parts that drew since it was last asked, each once.
export function takeUpdates() {
    return [...new Set(updates.splice(0))].sort();
}
