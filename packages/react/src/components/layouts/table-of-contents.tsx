import type { ContainerSize } from '@halogenhq/core';
import { type RefObject, useCallback, useEffect, useRef, useState } from 'react';
import { sectionId } from '@/components/fields/section';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Whole class names, so that Tailwind finds them: the form's container is as wide as the row of its sections.
const hidden: Record<ContainerSize | 'default', string> = {
    default: 'hidden',
    xs: '@xs/form:hidden',
    sm: '@sm/form:hidden',
    md: '@md/form:hidden',
    lg: '@lg/form:hidden',
    xl: '@xl/form:hidden',
    '2xl': '@2xl/form:hidden',
    '3xl': '@3xl/form:hidden',
    '4xl': '@4xl/form:hidden',
    '5xl': '@5xl/form:hidden',
    '6xl': '@6xl/form:hidden',
    '7xl': '@7xl/form:hidden',
};

// A page of settings draws it as a `line`, as tabs are; a form's own can follow a record's tabs, so it is quieter.
// 2.75rem high, which the page's sticky offset adds while the table of contents shows, so that the
// next sticky layer sticks under it and the focus scrolls clear of it. It hides from `hiddenFrom`, where the form's
// sections sit side by side, and then leaves the offset alone.
export function TableOfContents({
    headings,
    hiddenFrom,
    isLine = false,
}: {
    headings: string[];
    hiddenFrom?: ContainerSize | 'default';
    isLine?: boolean;
}) {
    const t = useTranslator();
    const [current, follow] = useSectionInView(headings.map(sectionId));
    const nav = useRef<HTMLElement>(null);
    const shown = useShown(nav);
    if (headings.length === 0) return null;
    return (
        <nav
            ref={nav}
            aria-label={t('forms.table_of_contents')}
            data-section-links={shown ? '' : undefined}
            className={cn(
                'sticky top-(--header-height) z-20 -mx-1 flex h-11 items-stretch bg-background text-sm',
                hiddenFrom && hidden[hiddenFrom],
            )}
        >
            <ul
                className={cn(
                    'flex min-w-0 overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x',
                    isLine ? 'mx-1 w-full gap-x-6 shadow-[inset_0_-1px_var(--border)]' : 'items-center gap-x-1 px-1',
                )}
            >
                {/* Sections of one heading share its link. */}
                {[...new Set(headings)].map((heading) => (
                    <li key={heading} className="flex shrink-0">
                        <a
                            href={`#${sectionId(heading)}`}
                            onClick={() => follow(sectionId(heading))}
                            aria-current={sectionId(heading) === current ? 'location' : undefined}
                            className={cn(
                                'inline-flex items-center font-medium text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-[current=location]:text-foreground',
                                isLine
                                    ? 'border-y-2 border-transparent focus-visible:ring-inset aria-[current=location]:border-b-foreground'
                                    : 'relative h-8 rounded-lg px-2.5 hit-area aria-[current=location]:bg-secondary',
                            )}
                        >
                            {heading}
                        </a>
                    </li>
                ))}
            </ul>
        </nav>
    );
}

// The ID of the last section, in the form's order, whose top has reached the sticky bars, the line that a link to a
// section scrolls it to (`scroll-padding-top`), or of the first while none has. At the foot of a page that has scrolled,
// where the last sections may never reach the bars, the last. A link that the user follows marks its own section, which
// the foot may keep from the bars too, until they scroll on their own.
function useSectionInView(ids: string[]) {
    const [current, setCurrent] = useState<string | undefined>(ids[0]);
    const followed = useRef<string>(undefined);
    // A slug holds no space.
    const key = ids.join(' ');
    useEffect(() => {
        let frame = 0;
        const update = () => {
            frame = 0;
            // Again at each scroll, since a section whose code loads after the page joins it late.
            const sections = key.split(' ').flatMap((id) => document.getElementById(id) ?? []);
            if (followed.current || sections.length === 0) return;
            const page = document.documentElement;
            const line = (Number.parseFloat(getComputedStyle(page).scrollPaddingTop) || 0) + 1;
            const atFoot = window.scrollY > 0 && window.scrollY + window.innerHeight >= page.scrollHeight - 1;
            const reached = sections.filter((section) => section.getBoundingClientRect().top <= line);
            setCurrent((atFoot ? sections.at(-1) : (reached.at(-1) ?? sections[0]))?.id);
        };
        const schedule = () => {
            frame ||= requestAnimationFrame(update);
        };
        const release = () => {
            followed.current = undefined;
        };
        update();
        const scrolls = ['wheel', 'touchmove', 'keydown'] as const;
        for (const type of scrolls) window.addEventListener(type, release, { passive: true });
        window.addEventListener('scroll', schedule, { passive: true });
        window.addEventListener('resize', schedule);
        return () => {
            cancelAnimationFrame(frame);
            for (const type of scrolls) window.removeEventListener(type, release);
            window.removeEventListener('scroll', schedule);
            window.removeEventListener('resize', schedule);
        };
    }, [key]);
    const follow = useCallback((id: string) => {
        followed.current = id;
        setCurrent(id);
    }, []);
    return [current, follow] as const;
}

// Whether the element displays, as its container's width decides, which only the browser knows.
function useShown(element: RefObject<HTMLElement | null>) {
    const [shown, setShown] = useState(true);
    useEffect(() => {
        const box = element.current?.parentElement;
        if (!box) return;
        const observer = new ResizeObserver(() => {
            if (element.current) setShown(getComputedStyle(element.current).display !== 'none');
        });
        observer.observe(box);
        return () => observer.disconnect();
    }, [element]);
    return shown;
}
