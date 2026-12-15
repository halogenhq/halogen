import { slug } from '@halogenhq/core';
import { useEffect, useState } from 'react';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** The id of the section headed `heading`, which the form's table of contents links to. */
export function sectionId(heading: string) {
    return `section-${slug(heading)}`;
}

/**
 * The form's table of contents: a link to each of its sections that shows, in order, held under the top bar as the page
 * scrolls, which marks the section in view as the current location. It is `--section-links-height` high, which the
 * page's sticky offset adds while it shows, so that the next sticky layer sticks under it and the focus scrolls clear
 * of it, and its links reach that height on a coarse pointer.
 */
export function TableOfContents({ headings }: { headings: string[] }) {
    const t = useTranslator();
    const current = useSectionInView(headings);
    if (headings.length === 0) return null;
    return (
        <nav
            aria-label={t('forms.table_of_contents')}
            data-section-links=""
            className="sticky top-topbar z-sticky -mx-1 flex h-(--section-links-height) items-center overflow-x-auto bg-background px-1 text-sm"
        >
            <ul className="flex gap-x-4">
                {headings.map((heading) => (
                    <li key={heading} className="shrink-0">
                        <a
                            href={`#${sectionId(heading)}`}
                            aria-current={heading === current ? 'location' : undefined}
                            className={cn(
                                'inline-flex items-center rounded-sm text-muted-foreground underline-offset-4 outline-none hover:text-foreground hover:underline focus-visible:ring-3 focus-visible:ring-ring/50 pointer-coarse:min-h-(--section-links-height)',
                                'aria-[current=location]:font-medium aria-[current=location]:text-foreground',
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

/**
 * The heading of the first section, in the form's order, that crosses the top half of the window, or the last one to
 * have done so, which an `IntersectionObserver` follows as the page scrolls.
 */
function useSectionInView(headings: string[]) {
    const [current, setCurrent] = useState<string | undefined>(headings[0]);
    const key = headings.join('\n');
    useEffect(() => {
        const sections = key.split('\n').flatMap((heading) => {
            const element = document.getElementById(sectionId(heading));
            return element ? [{ heading, element }] : [];
        });
        if (sections.length === 0) return;
        const shown = new Set<Element>();
        const observer = new IntersectionObserver(
            (entries) => {
                for (const entry of entries) {
                    if (entry.isIntersecting) shown.add(entry.target);
                    else shown.delete(entry.target);
                }
                const first = sections.find(({ element }) => shown.has(element));
                if (first) setCurrent(first.heading);
            },
            { rootMargin: '0px 0px -50% 0px' },
        );
        for (const { element } of sections) observer.observe(element);
        return () => observer.disconnect();
    }, [key]);
    return current;
}
