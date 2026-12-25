import type { Measure, Size } from '@halogenhq/core/chart-layout';
import { getStringWidth } from 'layerchart/utils/string';

// Before the first measure, and where nothing lays the page out.
const INITIAL: Size = { width: 320, height: 200 };

// The size of the element that `attach` takes, and the width of a text in its font.
export function useBox() {
    let size = $state.raw(INITIAL);
    let font = $state.raw<Partial<CSSStyleDeclaration>>({ fontSize: '12px' });
    const measure: Measure = (text) => getStringWidth(text, font as CSSStyleDeclaration) ?? 0;

    function attach(box: HTMLElement) {
        const { fontFamily, fontSize, fontWeight } = getComputedStyle(box);
        font = { fontFamily, fontSize, fontWeight };
        const read = () => {
            const { clientWidth: width, clientHeight: height } = box;
            if (width > 0 && height > 0) size = { width, height };
        };
        const observer = new ResizeObserver(read);
        observer.observe(box);
        read();
        return () => observer.disconnect();
    }

    return {
        get size() {
            return size;
        },
        measure,
        attach,
    };
}
