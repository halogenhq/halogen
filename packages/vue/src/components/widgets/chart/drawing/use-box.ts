import type { Measure, Size } from '@halogenhq/core/chart-layout';
import { measureTextWidth } from '@unovis/ts';
import { onMounted, onUnmounted, ref, shallowRef, type Ref } from 'vue';

// Before the first measure, and where nothing lays the page out.
const INITIAL: Size = { width: 320, height: 200 };

// The size of the element, and the width of a text in its font.
export function useBox(element: Readonly<Ref<HTMLElement | null>>) {
    const size = shallowRef(INITIAL);
    const font = ref('12px sans-serif');
    const measure: Measure = (text) => measureTextWidth(text, font.value);
    let observer: ResizeObserver | undefined;

    onMounted(() => {
        const box = element.value!;
        const { fontWeight, fontSize, fontFamily } = getComputedStyle(box);
        if (fontSize && fontFamily) font.value = `${fontWeight || 'normal'} ${fontSize} ${fontFamily}`;
        const read = () => {
            const { clientWidth: width, clientHeight: height } = box;
            if (width > 0 && height > 0) size.value = { width, height };
        };
        observer = new ResizeObserver(read);
        observer.observe(box);
        read();
    });
    onUnmounted(() => observer?.disconnect());
    return { size, measure };
}
