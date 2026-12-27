// The FLIP pattern on the Web Animations API, as UI SDK's `createReorder` documents it for `step`.

const DURATION = 200;
// The curve of what moves in shadcn's registry, such as a toast.
const EASING = 'cubic-bezier(0.22, 1, 0.36, 1)';
const ID = 'halogen-glide';

type Point = { x: number; y: number };
// `at` is where the item is laid out in its grid, and `drawn` where the user sees it.
type Place = { at: Point; drawn: Point };

const from = (origin: DOMRect, { x, y }: DOMRect): Point => ({ x: x - origin.x, y: y - origin.y });

function places(grid: Element): Map<Element, Place> {
    const origin = grid.getBoundingClientRect();
    const copy = document.querySelector('[data-drag-preview]');
    return new Map(
        [...grid.children].map((item) => {
            // A drop starts from the copy under the pointer.
            if (copy && item.hasAttribute('data-dragging')) {
                const at = from(origin, copy.getBoundingClientRect());
                return [item, { at, drawn: at }];
            }
            const at = from(origin, item.getBoundingClientRect());
            const shift = shiftOf(item);
            return [item, { at, drawn: { x: at.x + shift.x, y: at.y + shift.y } }];
        }),
    );
}

const running = (part: Element) => part.getAnimations().find(({ id }) => id === ID);

// How far a glide still has to go.
function shiftOf(item: Element): Point {
    const part = [...item.children].find(running);
    if (!part) return { x: 0, y: 0 };
    const { e, f } = new DOMMatrixReadOnly(getComputedStyle(part).transform);
    return { x: e, y: f };
}

// Reads where the items of the grid in `root` are before a change to them, and returns what makes them glide from there
// once the change is drawn. What each item holds glides rather than the item, since a drag finds its place by the items'
// boxes, and a box on its way would pass under the pointer and turn the drag round.
export function glide(root: Element | null): () => void {
    const grid = root?.querySelector('[data-slot=grid]');
    if (!grid || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return () => {};
    const before = places(grid);
    return () => {
        const origin = grid.getBoundingClientRect();
        for (const item of grid.children) {
            const start = before.get(item);
            if (!start || item.hasAttribute('data-dragging')) continue;
            const to = from(origin, item.getBoundingClientRect());
            // One that stays goes on with the glide it may have.
            if (Math.round(start.at.x - to.x) === 0 && Math.round(start.at.y - to.y) === 0) continue;
            const transform = [`translate(${start.drawn.x - to.x}px, ${start.drawn.y - to.y}px)`, 'none'];
            for (const part of item.children) {
                running(part)?.cancel();
                part.animate({ transform }, { id: ID, duration: DURATION, easing: EASING });
            }
        }
    };
}
