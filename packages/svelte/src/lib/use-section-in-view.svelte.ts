import { untrack } from 'svelte';

const SCROLLS = ['wheel', 'touchmove', 'keydown'] as const;

// The ID of the last section, in the form's order, whose top has reached the sticky bars, the line that a link to a
// section scrolls it to (`scroll-padding-top`), or of the first while none has. At the foot of a page that has scrolled,
// where the last sections may never reach the bars, the last. A link that the user follows marks its own section, which
// the foot may keep from the bars too, until they scroll on their own.
export function useSectionInView(ids: () => string[]) {
    let current = $state<string | undefined>(untrack(ids)[0]);
    let followed = false;
    // A slug holds no space.
    const key = $derived(ids().join(' '));

    function update() {
        // Again at each scroll, since a section whose code loads after the page joins it late.
        const sections = key.split(' ').flatMap((id) => document.getElementById(id) ?? []);
        if (followed || sections.length === 0) return;
        const page = document.documentElement;
        const line = (Number.parseFloat(getComputedStyle(page).scrollPaddingTop) || 0) + 1;
        const atFoot = window.scrollY > 0 && window.scrollY + window.innerHeight >= page.scrollHeight - 1;
        const reached = sections.filter((section) => section.getBoundingClientRect().top <= line);
        current = (atFoot ? sections.at(-1) : (reached.at(-1) ?? sections[0]))?.id;
    }

    $effect(() => {
        let frame = 0;
        const schedule = () => {
            frame ||= requestAnimationFrame(() => {
                frame = 0;
                update();
            });
        };
        const release = () => (followed = false);
        update();
        for (const type of SCROLLS) window.addEventListener(type, release, { passive: true });
        window.addEventListener('scroll', schedule, { passive: true });
        window.addEventListener('resize', schedule);
        return () => {
            cancelAnimationFrame(frame);
            for (const type of SCROLLS) window.removeEventListener(type, release);
            window.removeEventListener('scroll', schedule);
            window.removeEventListener('resize', schedule);
        };
    });

    return {
        get current() {
            return current;
        },
        follow: (id: string) => {
            followed = true;
            current = id;
        },
    };
}
