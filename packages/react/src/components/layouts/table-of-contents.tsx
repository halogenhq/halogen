import { slug } from '@halogenhq/core';
import { useTranslator } from '@/lib/i18n';

/** The id of the section headed `heading`, which the form's table of contents links to. */
export function sectionId(heading: string) {
    return `section-${slug(heading)}`;
}

/** The form's table of contents: a link to each of its sections that shows, in order. */
export function TableOfContents({ headings }: { headings: string[] }) {
    const t = useTranslator();
    if (headings.length === 0) return null;
    return (
        <nav aria-label={t('forms.table_of_contents')} className="text-sm">
            <ul className="flex flex-wrap gap-x-4 gap-y-1">
                {headings.map((heading) => (
                    <li key={heading}>
                        <a
                            href={`#${sectionId(heading)}`}
                            className="rounded-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                        >
                            {heading}
                        </a>
                    </li>
                ))}
            </ul>
        </nav>
    );
}
